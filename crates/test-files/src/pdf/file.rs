//! Puts the parts of a PDF file together.

use pdf_writer::types::AnnotationType;
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, TextStr};

use super::shared::Shared;
use super::{Annotation, Box, Page};

/// The width and height of an A4 page in points.
const A4: (f32, f32) = (595.0, 842.0);

/// Hands out the numbers of the objects in a file.
pub(super) struct Numbers(i32);

impl Numbers {
    /// Returns the next free number.
    pub(super) fn next(&mut self) -> Ref {
        self.0 += 1;
        Ref::new(self.0)
    }
}

/// Returns the bytes of a PDF file with `pages`.
#[must_use]
pub fn build(pages: Vec<Page>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut numbers = Numbers(0);
    let (catalog, tree) = (numbers.next(), numbers.next());
    write_pages(&mut pdf, &mut numbers, tree, pages);
    pdf.catalog(catalog).pages(tree);
    pdf.finish()
}

/// Returns the bytes of a PDF file with `pages` that has layers.
#[must_use]
pub fn build_with_layers(pages: Vec<Page>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut numbers = Numbers(0);
    let (catalog, tree, layer) = (numbers.next(), numbers.next(), numbers.next());
    write_pages(&mut pdf, &mut numbers, tree, pages);
    let mut group = pdf.indirect(layer).dict();
    group.pair(Name(b"Type"), Name(b"OCG"));
    group.pair(Name(b"Name"), TextStr("Notes"));
    group.finish();
    let mut writer = pdf.catalog(catalog);
    writer.pages(tree);
    let mut layers = writer.insert(Name(b"OCProperties")).dict();
    layers.insert(Name(b"OCGs")).array().item(layer);
    layers.insert(Name(b"D")).dict();
    layers.finish();
    writer.finish();
    pdf.finish()
}

/// Writes all pages and the list of them, which gets the number `tree`.
fn write_pages(pdf: &mut Pdf, numbers: &mut Numbers, tree: Ref, pages: Vec<Page>) {
    let shared = Shared::write(pdf, numbers);
    let refs: Vec<Ref> = pages
        .into_iter()
        .map(|page| write_page(pdf, numbers, tree, &shared, page))
        .collect();
    pdf.pages(tree)
        .count(i32::try_from(refs.len()).unwrap_or(i32::MAX))
        .kids(refs);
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
    if let Some(part) = page.visible_part {
        writer.crop_box(corners(part));
    }
    writer.rotate(page.rotation);
    writer.contents(content);
    writer.annotations(annotations);
    shared.list_in(&mut writer.resources());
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
        Annotation::Redact(_) | Annotation::RedactParts(..) => {
            // The writer has no function for this kind of annotation
            let mut mark = pdf.indirect(id).dict();
            mark.pair(Name(b"Type"), Name(b"Annot"));
            mark.pair(Name(b"Subtype"), Name(b"Redact"));
            mark.pair(Name(b"Rect"), area);
            if let Annotation::RedactParts(_, parts) = annotation {
                mark.insert(Name(b"QuadPoints"))
                    .array()
                    .items(parts.into_iter().flat_map(quad));
            }
        }
    }
    id
}

/// Returns the rectangle by two of its corners, as PDF files store it.
fn corners([x, y, width, height]: Box) -> Rect {
    Rect::new(x, y, x + width, y + height)
}

/// Returns the four corners of a rectangle as x and y, in the order that PDF editors use.
fn quad([x, y, width, height]: Box) -> [f32; 8] {
    let (right, top) = (x + width, y + height);
    [x, top, right, top, x, y, right, y]
}
