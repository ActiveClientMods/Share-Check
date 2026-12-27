//! Puts the parts of a PDF file together.

use pdf_writer::types::{AnnotationType, BlendMode};
use pdf_writer::{Content, Name, Pdf, Rect, Ref};

use super::{Annotation, Box, Page};

/// The width and height of an A4 page in points.
const A4: (f32, f32) = (595.0, 842.0);

/// Hands out the numbers of the objects in a file.
struct Numbers(i32);

impl Numbers {
    /// Returns the next free number.
    fn next(&mut self) -> Ref {
        self.0 += 1;
        Ref::new(self.0)
    }
}

/// The objects that all pages use.
struct Shared {
    /// The font of all text.
    font: Ref,
    /// A black image of one pixel.
    black: Ref,
    /// An image of light pixels.
    photo: Ref,
    /// A black image that is fully transparent.
    see_through: Ref,
}

/// Returns the bytes of a PDF file with `pages`.
#[must_use]
pub fn build(pages: Vec<Page>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut numbers = Numbers(0);
    let catalog = numbers.next();
    let tree = numbers.next();
    let shared = write_shared(&mut pdf, &mut numbers);

    let refs: Vec<Ref> = pages
        .into_iter()
        .map(|page| write_page(&mut pdf, &mut numbers, tree, &shared, page))
        .collect();
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree)
        .count(i32::try_from(refs.len()).unwrap_or(i32::MAX))
        .kids(refs);
    pdf.finish()
}

/// Writes the font and the images.
fn write_shared(pdf: &mut Pdf, numbers: &mut Numbers) -> Shared {
    let shared = Shared {
        font: numbers.next(),
        black: numbers.next(),
        photo: numbers.next(),
        see_through: numbers.next(),
    };
    pdf.type1_font(shared.font)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    write_image(pdf, shared.black, &[0], None);
    write_image(pdf, shared.photo, &[200], None);
    let mask = numbers.next();
    write_image(pdf, mask, &[0], None);
    write_image(pdf, shared.see_through, &[0], Some(mask));
    shared
}

/// Writes a grey image that is one pixel high, optionally with a mask that says where it is opaque.
fn write_image(pdf: &mut Pdf, id: Ref, pixels: &[u8], mask: Option<Ref>) {
    let mut image = pdf.image_xobject(id, pixels);
    image.width(i32::try_from(pixels.len()).unwrap_or(i32::MAX));
    image.height(1);
    image.color_space().device_gray();
    image.bits_per_component(8);
    if let Some(mask) = mask {
        image.s_mask(mask);
    }
}

/// Writes a page with its content and annotations and returns its number.
fn write_page(pdf: &mut Pdf, numbers: &mut Numbers, tree: Ref, shared: &Shared, page: Page) -> Ref {
    let id = numbers.next();
    let content = numbers.next();
    pdf.stream(content, &page.content.finish());
    let annotations: Vec<Ref> = page
        .annotations
        .into_iter()
        .map(|annotation| write_annotation(pdf, numbers, annotation))
        .collect();

    let mut writer = pdf.page(id);
    writer.parent(tree);
    writer.media_box(Rect::new(0.0, 0.0, A4.0, A4.1));
    writer.rotate(page.rotation);
    writer.contents(content);
    writer.annotations(annotations);
    let mut resources = writer.resources();
    resources.fonts().pair(Name(b"Text"), shared.font);
    resources
        .x_objects()
        .pair(Name(b"Black"), shared.black)
        .pair(Name(b"Photo"), shared.photo)
        .pair(Name(b"SeeThrough"), shared.see_through);
    let mut states = resources.ext_g_states();
    states
        .insert(Name(b"HalfOpaque"))
        .start::<pdf_writer::writers::ExtGraphicsState>()
        .non_stroking_alpha(0.5);
    states
        .insert(Name(b"Highlighter"))
        .start::<pdf_writer::writers::ExtGraphicsState>()
        .blend_mode(BlendMode::Multiply);
    id
}

/// Writes an annotation with what it looks like and returns its number.
fn write_annotation(pdf: &mut Pdf, numbers: &mut Numbers, annotation: Annotation) -> Ref {
    let id = numbers.next();
    let area = corners(annotation.area());
    match annotation {
        Annotation::Square(area_box, shade) => {
            let look = numbers.next();
            let [x, y, width, height] = area_box;
            let mut content = Content::new();
            content
                .set_fill_gray(shade)
                .rect(x, y, width, height)
                .fill_nonzero();
            pdf.form_xobject(look, &content.finish()).bbox(area);
            let mut writer = pdf.annotation(id);
            writer.subtype(AnnotationType::Square).rect(area);
            writer.appearance().normal().stream(look);
        }
        Annotation::Redact(_) => {
            // The writer has no function for this kind of annotation
            let mut mark = pdf.indirect(id).dict();
            mark.pair(Name(b"Type"), Name(b"Annot"));
            mark.pair(Name(b"Subtype"), Name(b"Redact"));
            mark.pair(Name(b"Rect"), area);
        }
    }
    id
}

/// Returns the rectangle by two of its corners, as PDF files store it.
fn corners([x, y, width, height]: Box) -> Rect {
    Rect::new(x, y, x + width, y + height)
}
