//! Finds the photos and files inside a document, so they can be checked too.

use std::collections::HashSet;

use hayro_syntax::Filter;
use hayro_syntax::object::{Dict, Name, Stream};

use super::PdfDocument;
use super::attached_files::{AttachedFile, attached_files};
use super::on_page::{page_area, place};
use crate::embedded::EmbeddedFile;
use crate::photo::unpack;

/// The most bytes that a packed photo may unpack to.
const LARGEST_PHOTO: u64 = 50 * 1024 * 1024;

/// Shows `visit` each file that is attached to the document and each photo on its pages, one after the
/// other. One that can't be unpacked has no content.
pub fn visit_files_inside(document: &PdfDocument, mut visit: impl FnMut(EmbeddedFile)) {
    for AttachedFile {
        name,
        description,
        place,
    } in attached_files(document)
    {
        let content = description.get::<Dict<'_>>(b"EF").and_then(|versions| {
            let stream: Stream<'_> = versions.get(b"F").or_else(|| versions.get(b"UF"))?;
            Some(stream.decoded_data().ok()?.into_owned())
        });
        visit(EmbeddedFile {
            name,
            holder: place,
            content: content.unwrap_or_default(),
        });
    }

    // The same photo can be on many pages, and a group can hold itself
    let mut seen = HashSet::new();
    for (page, number) in document.pdf().pages().iter().zip(1..) {
        let mut lists = vec![page.resources().x_objects.clone()];
        while let Some(list) = lists.pop() {
            for name in list.keys() {
                let Some(object) = list.get::<Stream<'_>>(&*name) else {
                    continue;
                };
                if !seen.insert(object.obj_id()) {
                    continue;
                }
                if let Some(content) = read_jpeg(&object) {
                    visit(EmbeddedFile {
                        name: None,
                        holder: place(page, number, page_area(page)),
                        content,
                    });
                }
                let resources = object.dict().get::<Dict<'_>>(b"Resources");
                lists.extend(resources.and_then(|resources| resources.get(b"XObject")));
            }
        }
    }
}

/// Returns a photo the way the camera wrote it, or `None` for other objects. Only the format JPEG gets into
/// a document without being written anew.
fn read_jpeg(object: &Stream<'_>) -> Option<Vec<u8>> {
    let is_image = object
        .dict()
        .get::<Name<'_>>(b"Subtype")
        .is_some_and(|kind| &*kind == b"Image");
    if !is_image {
        return None;
    }
    match object.filters().as_slice() {
        [Filter::DctDecode] => Some(object.raw_data().into_owned()),
        [Filter::FlateDecode, Filter::DctDecode] => {
            Some(unpack(&object.raw_data(), LARGEST_PHOTO).unwrap_or_default())
        }
        _ => None,
    }
}
