//! What is painted on a page, in the order it is painted.

use pdf_writer::types::TextRenderingMode;
use pdf_writer::{Content, Name, Str};

use super::Annotation;

/// A rectangle by its left and lower edge, its width and its height, in points from the lower left corner of the page.
pub type Box = [f32; 4];

/// The size of letters written with [`Page::text`].
const TEXT_SIZE: f32 = 12.0;

/// An A4 page. Each method paints on top of what is there already.
pub struct Page {
    /// The painting instructions.
    pub(super) content: Content,
    /// The annotations on top.
    pub(super) annotations: Vec<Annotation>,
    /// By how many degrees viewers turn the page clockwise.
    pub(super) rotation: i32,
    /// The part of the page that viewers show, if not all of it.
    pub(super) visible_part: Option<Box>,
    /// The photos on it.
    pub(super) photos: Vec<Photo>,
}

/// A photo as the camera wrote it.
pub(super) struct Photo {
    /// The JPEG file.
    pub(super) content: Vec<u8>,
    /// Whether it is in a group instead of on the page itself.
    pub(super) is_in_group: bool,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            content: Content::new(),
            annotations: Vec::new(),
            rotation: 0,
            visible_part: None,
            photos: Vec::new(),
        }
    }
}

impl Page {
    /// Creates an empty page.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes one line of black text whose baseline starts at `x` and `y`.
    #[must_use]
    pub fn text(self, x: f32, y: f32, text: &str) -> Self {
        self.colored_text(x, y, text, 0.0)
    }

    /// Writes one line of text whose shade goes from 0 for black to 1 for white.
    #[must_use]
    pub fn colored_text(self, x: f32, y: f32, text: &str, shade: f32) -> Self {
        self.write(x, y, text, TextRenderingMode::Fill, shade)
    }

    /// Writes one line that no viewer shows, as text recognition adds it to scanned pages.
    #[must_use]
    pub fn invisible_text(self, x: f32, y: f32, text: &str) -> Self {
        self.write(x, y, text, TextRenderingMode::Invisible, 0.0)
    }

    /// Writes one line of text in the given way.
    fn write(self, x: f32, y: f32, text: &str, mode: TextRenderingMode, shade: f32) -> Self {
        self.paint(|content| {
            content.begin_text();
            content.set_font(Name(b"Text"), TEXT_SIZE);
            content.set_text_rendering_mode(mode);
            content.set_fill_gray(shade);
            content.next_line(x, y);
            content.show(Str(&latin1(text)));
            content.end_text();
        })
    }

    /// Fills a rectangle. Its shade goes from 0 for black to 1 for white.
    #[must_use]
    pub fn bar(self, [x, y, width, height]: Box, shade: f32) -> Self {
        self.paint(|content| {
            content.set_fill_gray(shade);
            content.rect(x, y, width, height);
            content.fill_nonzero();
        })
    }

    /// Paints the object named `name` over a rectangle. There are the images `Black`, `Photo`, `SeeThrough` and
    /// `Stencil`, and the group `Group` with a black square in it.
    #[must_use]
    pub fn image(self, name: &str, [x, y, width, height]: Box) -> Self {
        self.paint(|content| {
            content.transform([width, 0.0, 0.0, height, x, y]);
            content.x_object(Name(name.as_bytes()));
        })
    }

    /// Adds a JPEG file, which can be in a group.
    #[must_use]
    pub fn photo(mut self, content: Vec<u8>, is_in_group: bool) -> Self {
        self.photos.push(Photo {
            content,
            is_in_group,
        });
        self
    }

    /// Puts what `add` adds on the layer with this number.
    #[must_use]
    pub fn on_layer(mut self, number: usize, add: impl FnOnce(Self) -> Self) -> Self {
        self.content
            .begin_marked_content_with_properties(Name(b"OC"))
            .properties_named(Name(format!("Layer{number}").as_bytes()));
        let mut page = add(self);
        page.content.end_marked_content();
        page
    }

    /// Paints with any instructions. What they set, such as colours, ends with them.
    #[must_use]
    pub fn paint(mut self, instructions: impl FnOnce(&mut Content)) -> Self {
        self.content.save_state();
        instructions(&mut self.content);
        self.content.restore_state();
        self
    }

    /// Adds an annotation.
    #[must_use]
    pub fn annotation(mut self, annotation: Annotation) -> Self {
        self.annotations.push(annotation);
        self
    }

    /// Shows only this part of the page.
    #[must_use]
    pub fn cropped(mut self, part: Box) -> Self {
        self.visible_part = Some(part);
        self
    }

    /// Turns the page clockwise by `degrees`, a multiple of 90.
    #[must_use]
    pub fn rotated(mut self, degrees: i32) -> Self {
        self.rotation = degrees;
        self
    }
}

/// Returns the bytes of `text` in the encoding of the font, with a question mark for letters it doesn't have.
fn latin1(text: &str) -> Vec<u8> {
    text.chars()
        .map(|letter| u8::try_from(u32::from(letter)).unwrap_or(b'?'))
        .collect()
}
