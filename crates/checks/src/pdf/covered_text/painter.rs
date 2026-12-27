//! Takes the painting instructions of a page and marks the letters that get covered.

use std::rc::Rc;

use hayro_interpret::font::GlyphRun;
use hayro_interpret::kurbo::{Affine, BezPath, Rect, Shape};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, FillRule, Image, ImageDrawProps, SoftMask,
};

use super::background::Background;
use super::letter::Letter;
use super::pixels::Pixels;
use super::region::{Outline, Region};
use super::shade::{
    Shade, cover_by_background, hiding_shade, is_invisible, is_opaque, opaque_color,
};
use crate::report::Cover;

/// An image that covers this part of a page is the page itself, as in a scan. The text below it
/// comes from text recognition and says what the image shows.
const WHOLE_PAGE: f64 = 0.8;

/// A group of things that are painted together.
struct Group {
    /// Whether the group and all groups around it are opaque.
    is_opaque: bool,
    /// How the group is mixed with what is below it.
    blend_mode: BlendMode,
}

/// Remembers the letters of a page and marks those that nobody can see.
pub struct Painter {
    /// The whole page.
    page: Rect,
    /// The letters in the order they are painted.
    letters: Vec<Letter>,
    /// Everything else that was painted so far.
    background: Background,
    /// The shapes that limit where paint can go now.
    limits: Vec<Rc<Outline>>,
    /// The groups around what is painted now, the innermost last.
    groups: Vec<Group>,
    /// The boxes around the images.
    images: Vec<Rect>,
}

impl Painter {
    /// Starts with an empty page of this size.
    pub fn new(page: Rect) -> Self {
        Self {
            page,
            letters: Vec::new(),
            background: Background::default(),
            limits: Vec::new(),
            groups: Vec::new(),
            images: Vec::new(),
        }
    }

    /// Returns the letters in the order they were painted.
    pub fn letters(&self) -> &[Letter] {
        &self.letters
    }

    /// Returns the boxes around the images.
    pub fn images(&self) -> &[Rect] {
        &self.images
    }

    /// Marks the letters in areas that are marked for removal.
    pub fn mark_redactions(&mut self, areas: &[Rect]) {
        for area in areas {
            for letter in &mut self.letters {
                if area.contains(letter.area.center()) {
                    letter.cover_with(|_| Some(Cover::RedactionMark));
                }
            }
        }
    }

    /// Returns whether something with this mask is painted without anything shining through its groups.
    fn is_opaque(&self, mask: Option<&SoftMask<'_>>) -> bool {
        mask.is_none() && self.groups.last().is_none_or(|group| group.is_opaque)
    }

    /// Returns how something with this blend mode is mixed with the page, together with its groups.
    fn blend_mode(&self, own: BlendMode) -> BlendMode {
        self.groups
            .iter()
            .map(|group| group.blend_mode)
            .chain([own])
            .find(|mode| *mode != BlendMode::Normal)
            .unwrap_or_default()
    }

    /// Returns whether an area is almost the whole page.
    fn fills_page(&self, area: Rect) -> bool {
        area.intersect(self.page).area() >= WHOLE_PAGE * self.page.area()
    }

    /// Covers the letters inside a region.
    fn cover_with_region(&mut self, region: &Region, shade: Shade) {
        let cover = match shade {
            Shade::Dark => Cover::DarkShape,
            Shade::Light => Cover::LightShape,
        };
        let area = region.bounds();
        let fills_page = self.fills_page(area);
        for letter in &mut self.letters {
            // A background below a scan also lies on its recognised text, but hides nothing
            if letter.area.overlaps(area) && (letter.is_drawn || !fills_page) {
                letter.cover_with(|point| region.contains(point).then_some(cover));
            }
        }
    }

    /// Covers the letters below an image, which is painted in `region`.
    fn cover_with_image(
        &mut self,
        image: &Image<'_, '_>,
        to_page: Affine,
        region: &Region,
        blend_mode: BlendMode,
    ) {
        let area = region.bounds();
        // Decoding takes long, so images without text below them are left out
        if self.fills_page(area) || !self.has_letter_in(area) {
            return;
        }
        let (width, height) = (f64::from(image.width()), f64::from(image.height()));
        let from_page = to_page.inverse();
        let pixels = Pixels::read(image);
        for letter in &mut self.letters {
            if letter.is_drawn && letter.area.overlaps(area) {
                letter.cover_with(|point| {
                    let place = from_page * point;
                    let shade = pixels
                        .hiding_shade(place.x / width, place.y / height, blend_mode)
                        .filter(|_| region.contains(point))?;
                    Some(match shade {
                        Shade::Dark => Cover::DarkShape,
                        Shade::Light => Cover::Image,
                    })
                });
            }
        }
    }

    /// Returns whether a letter that viewers draw is in this area.
    fn has_letter_in(&self, area: Rect) -> bool {
        self.letters
            .iter()
            .any(|letter| letter.is_drawn && letter.area.overlaps(area))
    }
}

impl<'a> Device<'a> for Painter {
    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, draw_mode: &DrawMode) {
        if is_invisible(&props.paint) {
            return;
        }
        let shade = self
            .is_opaque(props.soft_mask.as_ref())
            .then(|| hiding_shade(&props.paint, self.blend_mode(props.blend_mode)))
            .flatten();
        let color = shade.and_then(|_| opaque_color(&props.paint));
        for outline in Outline::of_paint(path, draw_mode, props.transform) {
            let region = Region::new(outline, &self.limits);
            if let Some(shade) = shade {
                self.cover_with_region(&region, shade);
            }
            self.background.add(region, color);
        }
    }

    fn push_clip_path(&mut self, clip_path: &ClipPath) {
        let outline = Outline::new(clip_path.path.clone(), clip_path.fill);
        self.limits.push(Rc::new(outline));
    }

    fn push_transparency_group(
        &mut self,
        opacity: f32,
        mask: Option<SoftMask<'a>>,
        blend_mode: BlendMode,
        _isolated: bool,
        _knockout: bool,
    ) {
        self.groups.push(Group {
            is_opaque: self.is_opaque(mask.as_ref()) && is_opaque(opacity),
            blend_mode,
        });
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, mode: &DrawMode) {
        let is_drawn = !matches!(mode, DrawMode::Invisible) && !is_invisible(&props.paint);
        let is_plain = is_drawn
            && self.is_opaque(props.soft_mask.as_ref())
            && self.blend_mode(props.blend_mode) == BlendMode::Normal;
        let color = is_plain.then(|| opaque_color(&props.paint)).flatten();
        for glyph in run.glyphs() {
            let mut letter = Letter::new(glyph, props.transform * glyph.transform(), is_drawn);
            if !self.page.contains(letter.area.center()) {
                continue;
            }
            if let Some(color) = color {
                let background = self.background.colors_in(letter.area);
                letter.cover_with(|point| cover_by_background(color, background(point)?));
            }
            self.letters.push(letter);
        }
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let pixels = Rect::new(0.0, 0.0, image.width().into(), image.height().into());
        let edge = props.transform * pixels.to_path(0.0);
        let region = Region::new(Outline::new(edge, FillRule::NonZero), &self.limits);
        self.images.push(region.bounds());
        if self.is_opaque(props.soft_mask.as_ref()) {
            let blend_mode = self.blend_mode(props.blend_mode);
            self.cover_with_image(&image, props.transform, &region, blend_mode);
        }
        self.background.add(region, None);
    }

    fn pop_clip(&mut self) {
        self.limits.pop();
    }

    fn pop_transparency_group(&mut self) {
        self.groups.pop();
    }
}
