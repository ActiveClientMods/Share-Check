//! Finds files inside the document, which most people don't notice.

use std::collections::HashSet;

use hayro_interpret::kurbo::Rect;
use hayro_syntax::object::{Array, Dict, String as PdfString};

use super::PdfDocument;
use super::on_page::{annotations, place, rectangle, to_page};
use super::text::read_text;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};

/// Finds files that are attached to the document or hang on a page.
pub struct AttachedFiles;

impl Check<PdfDocument> for AttachedFiles {
    fn id(&self) -> CheckId {
        CheckId::AttachedFiles
    }

    fn run(&self, document: &PdfDocument, findings: &mut Findings) -> Result<(), CheckError> {
        for file in attached_files(document) {
            findings.add(Finding::AttachedFile {
                name: file.name,
                severity: Severity::Medium,
                place: file.place,
            });
        }
        Ok(())
    }
}

/// A file inside the document.
pub struct AttachedFile<'a> {
    /// Its name, if it has one.
    pub name: Option<String>,
    /// What the document says about it. It leads to the content.
    pub description: Dict<'a>,
    /// Where it is.
    pub place: Place,
}

/// Returns the files that are attached to the document or hang on a page.
pub fn attached_files(document: &PdfDocument) -> Vec<AttachedFile<'_>> {
    let mut files: Vec<AttachedFile<'_>> = attached_to(document)
        .into_iter()
        .filter_map(|description| describe(description, Place::Document))
        .collect();
    for (page, number) in document.pdf().pages().iter().zip(1..) {
        for annotation in annotations(page) {
            let Some(description) = annotation.get::<Dict<'_>>(b"FS") else {
                continue;
            };
            let area =
                to_page(page).transform_rect_bbox(rectangle(&annotation).unwrap_or(Rect::ZERO));
            files.extend(describe(description, place(page, number, area)));
        }
    }
    files
}

/// Returns a file if it is inside the document. Others are only links to a file elsewhere.
fn describe(description: Dict<'_>, place: Place) -> Option<AttachedFile<'_>> {
    if !description.contains_key(b"EF") {
        return None;
    }
    // The newer key can hold all letters
    let name = [b"UF".as_slice(), b"F", b"Desc"]
        .into_iter()
        .find_map(|key| read_text(description.get::<PdfString<'_>>(key)?.as_bytes()));
    Some(AttachedFile {
        name,
        description,
        place,
    })
}

/// Returns the descriptions of the files that are attached to the document as a whole.
///
/// They are the leaves of a tree. A hostile document can make it lead back to itself, so each branch is
/// only followed once.
fn attached_to(document: &PdfDocument) -> Vec<Dict<'_>> {
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    let mut branches: Vec<Dict<'_>> = document
        .catalog()
        .and_then(|catalog| catalog.get::<Dict<'_>>(b"Names"))
        .and_then(|names| names.get(b"EmbeddedFiles"))
        .into_iter()
        .collect();
    while let Some(branch) = branches.pop() {
        if branch.obj_id().is_some_and(|id| !seen.insert(id)) {
            continue;
        }
        if let Some(entries) = branch.get::<Array<'_>>(b"Names") {
            // Names and files take turns, and only the files are dictionaries
            files.extend(entries.filter_iter::<Dict<'_>>());
        }
        if let Some(kids) = branch.get::<Array<'_>>(b"Kids") {
            branches.extend(kids.filter_iter::<Dict<'_>>());
        }
    }
    files
}
