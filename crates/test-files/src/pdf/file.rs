//! Puts the parts of a PDF file together.

use pdf_writer::types::AnnotationType;
use pdf_writer::writers::Catalog;
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

use super::page::Photo;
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
    Document::new(pages).build()
}

/// A PDF document with more than pages.
#[derive(Default)]
pub struct Document {
    /// The pages.
    pages: Vec<Page>,
    /// The names of the layers, and whether each is switched on.
    layers: Vec<(&'static str, bool)>,
    /// Whether layers are switched off unless the document says otherwise.
    has_layers_off: bool,
    /// Whether something is shown only while a layer is switched off.
    has_layer_rule: bool,
    /// The names of the files attached to the document as a whole.
    attached: Vec<(&'static str, Vec<u8>)>,
    /// Whether the list of attached files leads back to itself.
    has_endless_list: bool,
    /// The names and values in the older list of properties.
    info: Vec<(&'static str, &'static str)>,
    /// The newer list of properties, which is XML.
    xmp: Option<String>,
}

impl Document {
    /// Creates a document with `pages`.
    #[must_use]
    pub fn new(pages: Vec<Page>) -> Self {
        Self {
            pages,
            ..Self::default()
        }
    }

    /// Adds a layer, which can be switched off. Pages use the first as number 0.
    #[must_use]
    pub fn layer(mut self, name: &'static str, is_on: bool) -> Self {
        self.layers.push((name, is_on));
        self
    }

    /// Switches all layers off at first and names those that are on, instead of those that are off.
    #[must_use]
    pub fn with_layers_off(mut self) -> Self {
        self.has_layers_off = true;
        self
    }

    /// Adds a rule that shows something only while the first layer is switched off.
    #[must_use]
    pub fn with_layer_rule(mut self) -> Self {
        self.has_layer_rule = true;
        self
    }

    /// Attaches a small file to the document as a whole.
    #[must_use]
    pub fn attach(self, name: &'static str) -> Self {
        self.attach_file(name, b"Invented content".to_vec())
    }

    /// Attaches a file with this content to the document as a whole.
    #[must_use]
    pub fn attach_file(mut self, name: &'static str, content: Vec<u8>) -> Self {
        self.attached.push((name, content));
        self
    }

    /// Makes the list of attached files lead back to itself, as a hostile document could.
    #[must_use]
    pub fn with_endless_file_list(mut self) -> Self {
        self.has_endless_list = true;
        self
    }

    /// Adds a property to the older list.
    #[must_use]
    pub fn info(mut self, name: &'static str, value: &'static str) -> Self {
        self.info.push((name, value));
        self
    }

    /// Adds the newer list of properties with this XML.
    #[must_use]
    pub fn xmp(mut self, packet: impl Into<String>) -> Self {
        self.xmp = Some(packet.into());
        self
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(self) -> Vec<u8> {
        let mut pdf = Pdf::new();
        let mut numbers = Numbers(0);
        let (catalog, tree) = (numbers.next(), numbers.next());
        let layers: Vec<(Ref, bool)> = self
            .layers
            .iter()
            .map(|(name, is_on)| (write_layer(&mut pdf, numbers.next(), name), *is_on))
            .collect();
        if self.has_layer_rule {
            write_layer_rule(&mut pdf, numbers.next(), &layers);
        }
        write_pages(&mut pdf, &mut numbers, tree, &layers, self.pages);
        let attached: Vec<(&str, Ref)> = self
            .attached
            .into_iter()
            .map(|(name, content)| (name, write_attached(&mut pdf, &mut numbers, name, &content)))
            .collect();

        let list = numbers.next();
        if !attached.is_empty() {
            write_file_list(&mut pdf, list, &attached, self.has_endless_list);
        }

        if !self.info.is_empty() {
            let mut info = pdf.document_info(numbers.next());
            for (name, value) in self.info {
                info.pair(Name(name.as_bytes()), TextStr(value));
            }
        }
        let xmp = self.xmp.map(|packet| {
            let id = numbers.next();
            pdf.metadata(id, packet.as_bytes());
            id
        });

        let mut writer = pdf.catalog(catalog);
        writer.pages(tree);
        if let Some(xmp) = xmp {
            writer.metadata(xmp);
        }
        if !layers.is_empty() {
            write_layer_list(&mut writer, &layers, self.has_layers_off);
        }
        if !attached.is_empty() {
            let mut names = writer.insert(Name(b"Names")).dict();
            names.pair(Name(b"EmbeddedFiles"), list);
        }
        writer.finish();
        pdf.finish()
    }
}

/// Writes a layer and returns its number, which is `id`.
fn write_layer(pdf: &mut Pdf, id: Ref, name: &str) -> Ref {
    let mut group = pdf.indirect(id).dict();
    group.pair(Name(b"Type"), Name(b"OCG"));
    group.pair(Name(b"Name"), TextStr(name));
    id
}

/// Writes a rule with the number `id` that shows something only while the first layer is switched off.
fn write_layer_rule(pdf: &mut Pdf, id: Ref, layers: &[(Ref, bool)]) {
    let mut rule = pdf.indirect(id).dict();
    rule.pair(Name(b"Type"), Name(b"OCMD"));
    rule.pair(Name(b"P"), Name(b"AllOff"));
    rule.insert(Name(b"OCGs"))
        .array()
        .items(layers.iter().take(1).map(|(layer, _)| *layer));
}

/// Writes which layers there are and which are switched on.
fn write_layer_list(catalog: &mut Catalog<'_>, layers: &[(Ref, bool)], are_off: bool) {
    let mut list = catalog.insert(Name(b"OCProperties")).dict();
    list.insert(Name(b"OCGs"))
        .array()
        .items(layers.iter().map(|(layer, _)| *layer));
    let mut start = list.insert(Name(b"D")).dict();
    if are_off {
        start.pair(Name(b"BaseState"), Name(b"OFF"));
    }
    let exceptions = layers.iter().filter(|(_, is_on)| *is_on == are_off);
    start
        .insert(Name(if are_off { b"ON" } else { b"OFF" }))
        .array()
        .items(exceptions.map(|(layer, _)| *layer));
}

/// Writes the list of attached files with the number `id`. An endless one names itself as its next part.
fn write_file_list(pdf: &mut Pdf, id: Ref, files: &[(&str, Ref)], is_endless: bool) {
    let mut list = pdf.indirect(id).dict();
    let mut entries = list.insert(Name(b"Names")).array();
    for (name, file) in files {
        entries.item(Str(name.as_bytes())).item(*file);
    }
    entries.finish();
    if is_endless {
        list.insert(Name(b"Kids")).array().item(id);
    }
}

/// Writes a file inside the document and returns the number of its description.
fn write_attached(pdf: &mut Pdf, numbers: &mut Numbers, name: &str, content: &[u8]) -> Ref {
    let (id, file) = (numbers.next(), numbers.next());
    pdf.embedded_file(file, content);
    pdf.file_spec(id)
        .path(Str(b"old-name"))
        .unic_file(TextStr(name))
        .embedded_file(file);
    id
}

/// Writes all pages and the list of them, which gets the number `tree`.
fn write_pages(
    pdf: &mut Pdf,
    numbers: &mut Numbers,
    tree: Ref,
    layers: &[(Ref, bool)],
    pages: Vec<Page>,
) {
    let layers = layers.iter().map(|(layer, _)| *layer).collect();
    let shared = Shared::write(pdf, numbers, layers);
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

    let photos: Vec<Ref> = page
        .photos
        .iter()
        .map(|photo| write_photo(pdf, numbers, photo))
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
    shared.list_in(&mut writer.resources(), &photos);
    id
}

/// Writes a photo the way the camera wrote it and returns its number, or that of a group with it inside.
fn write_photo(pdf: &mut Pdf, numbers: &mut Numbers, photo: &Photo) -> Ref {
    let id = numbers.next();
    let mut image = pdf.image_xobject(id, &photo.content);
    image.width(1).height(1);
    image.color_space().device_gray();
    image.bits_per_component(8);
    image.filter(Filter::DctDecode);
    image.finish();
    if !photo.is_in_group {
        return id;
    }
    let group = numbers.next();
    let mut form = pdf.form_xobject(group, b"");
    form.bbox(Rect::new(0.0, 0.0, 1.0, 1.0));
    // A hostile document can have a group that holds itself
    form.resources()
        .x_objects()
        .pair(Name(b"Photo"), id)
        .pair(Name(b"Itself"), group);
    form.finish();
    group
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
        Annotation::Comment {
            kind, text, author, ..
        } => {
            let mut writer = pdf.indirect(id).dict();
            writer.pair(Name(b"Type"), Name(b"Annot"));
            writer.pair(Name(b"Subtype"), Name(kind.as_bytes()));
            writer.pair(Name(b"Rect"), area);
            writer.pair(Name(b"Contents"), TextStr(text));
            writer.pair(Name(b"T"), TextStr(author));
        }
        Annotation::File(_, name) => {
            let file = write_attached(pdf, numbers, name, b"Invented content");
            let mut writer = pdf.indirect(id).dict();
            writer.pair(Name(b"Type"), Name(b"Annot"));
            writer.pair(Name(b"Subtype"), Name(b"FileAttachment"));
            writer.pair(Name(b"Rect"), area);
            writer.pair(Name(b"FS"), file);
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
