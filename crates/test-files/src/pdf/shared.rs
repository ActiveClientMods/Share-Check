//! Fonts, images and other objects that every page can use by name.

use pdf_writer::types::{BlendMode, FunctionShadingType, MaskType, PaintType, TilingType};
use pdf_writer::writers::{ExtGraphicsState, Resources};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};

use super::file::Numbers;

/// The numbers of the shared objects.
pub(super) struct Shared {
    /// The font of all text.
    font: Ref,
    /// A font that no viewer can read.
    broken_font: Ref,
    /// A black image of one pixel.
    black: Ref,
    /// An image of light pixels.
    photo: Ref,
    /// A black image that is fully transparent.
    see_through: Ref,
    /// An image without colours. It is painted in the colour that is set.
    stencil: Ref,
    /// A group with a black square in it.
    group: Ref,
    /// The shape of a soft mask, which lets half of the paint through.
    mask: Ref,
    /// A gradient from red to blue.
    gradient: Ref,
    /// The colours of the gradient.
    gradient_colors: Ref,
    /// Thin lines with gaps.
    stripes: Ref,
    /// The layers of the document.
    layers: Vec<Ref>,
}

impl Shared {
    /// Writes the objects. The `layers` are in the document already.
    pub(super) fn write(pdf: &mut Pdf, numbers: &mut Numbers, layers: Vec<Ref>) -> Self {
        let shared = Self {
            font: numbers.next(),
            broken_font: numbers.next(),
            black: numbers.next(),
            photo: numbers.next(),
            see_through: numbers.next(),
            stencil: numbers.next(),
            group: numbers.next(),
            mask: numbers.next(),
            gradient: numbers.next(),
            gradient_colors: numbers.next(),
            stripes: numbers.next(),
            layers,
        };
        pdf.type1_font(shared.font)
            .base_font(Name(b"Helvetica"))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
        let mut font = pdf.indirect(shared.broken_font).dict();
        font.pair(Name(b"Type"), Name(b"Font"));
        font.pair(Name(b"Subtype"), Name(b"Invented"));
        font.finish();
        write_image(pdf, shared.black, 0, None);
        write_image(pdf, shared.photo, 200, None);
        let transparent = numbers.next();
        write_image(pdf, transparent, 0, None);
        write_image(pdf, shared.see_through, 0, Some(transparent));
        let mut stencil = pdf.image_xobject(shared.stencil, &[0]);
        stencil.width(1).height(1).image_mask(true);
        stencil.bits_per_component(1);
        stencil.finish();
        write_group(pdf, shared.group, 0.0, 1.0);
        write_group(pdf, shared.mask, 0.5, 1000.0);
        write_patterns(pdf, &shared);
        shared
    }

    /// Lists the objects by name in the resources of a page, and the `photos` that only it has.
    pub(super) fn list_in(&self, resources: &mut Resources<'_>, photos: &[Ref]) {
        resources
            .fonts()
            .pair(Name(b"Text"), self.font)
            .pair(Name(b"Broken"), self.broken_font);
        let mut objects = resources.x_objects();
        for (photo, number) in photos.iter().zip(0..) {
            objects.pair(Name(format!("Photo{number}").as_bytes()), *photo);
        }
        objects
            .pair(Name(b"Black"), self.black)
            .pair(Name(b"Photo"), self.photo)
            .pair(Name(b"SeeThrough"), self.see_through)
            .pair(Name(b"Stencil"), self.stencil)
            .pair(Name(b"Group"), self.group);
        objects.finish();
        resources
            .patterns()
            .pair(Name(b"Gradient"), self.gradient)
            .pair(Name(b"Stripes"), self.stripes);
        let mut layers = resources.insert(Name(b"Properties")).dict();
        for (layer, number) in self.layers.iter().zip(0..) {
            layers.pair(Name(format!("Layer{number}").as_bytes()), *layer);
        }
        layers.finish();
        let mut states = resources.ext_g_states();
        let mut state = states
            .insert(Name(b"HalfOpaque"))
            .start::<ExtGraphicsState<'_>>();
        state.non_stroking_alpha(0.5);
        state.finish();
        let mut state = states
            .insert(Name(b"Highlighter"))
            .start::<ExtGraphicsState<'_>>();
        state.blend_mode(BlendMode::Multiply);
        state.finish();
        let mut state = states
            .insert(Name(b"Masked"))
            .start::<ExtGraphicsState<'_>>();
        state
            .soft_mask()
            .subtype(MaskType::Luminosity)
            .group(self.mask);
    }
}

/// Writes a grey image of one pixel, optionally with a mask that says how opaque it is.
fn write_image(pdf: &mut Pdf, id: Ref, shade: u8, mask: Option<Ref>) {
    let pixels = [shade];
    let mut image = pdf.image_xobject(id, &pixels);
    image.width(1).height(1);
    image.color_space().device_gray();
    image.bits_per_component(8);
    if let Some(mask) = mask {
        image.s_mask(mask);
    }
}

/// Writes a group with a grey square whose sides have this length.
fn write_group(pdf: &mut Pdf, id: Ref, shade: f32, side: f32) {
    let mut content = Content::new();
    content.set_fill_gray(shade);
    content.rect(0.0, 0.0, side, side).fill_nonzero();
    let content = content.finish();
    let mut form = pdf.form_xobject(id, &content);
    form.bbox(Rect::new(0.0, 0.0, side, side));
    form.group().transparency().color_space().device_gray();
}

/// Writes the gradient and the stripes.
fn write_patterns(pdf: &mut Pdf, shared: &Shared) {
    let mut gradient = pdf.shading_pattern(shared.gradient);
    let mut shading = gradient.function_shading();
    shading.shading_type(FunctionShadingType::Axial);
    shading.color_space().device_rgb();
    shading.coords([0.0, 0.0, 600.0, 0.0]).extend([true, true]);
    shading.function(shared.gradient_colors);
    shading.finish();
    gradient.finish();
    pdf.exponential_function(shared.gradient_colors)
        .domain([0.0, 1.0])
        .c0([1.0, 0.0, 0.0])
        .c1([0.0, 0.0, 1.0])
        .n(1.0);

    let mut content = Content::new();
    content.rect(0.0, 0.0, 1.0, 10.0).fill_nonzero();
    let content = content.finish();
    let mut stripes = pdf.tiling_pattern(shared.stripes, &content);
    stripes
        .tiling_type(TilingType::ConstantSpacing)
        .paint_type(PaintType::Colored)
        .bbox(Rect::new(0.0, 0.0, 10.0, 10.0))
        .x_step(10.0)
        .y_step(10.0);
    stripes.resources();
}
