//! Finds comments, which many viewers only show as a small icon or not at all.

use hayro_interpret::kurbo::Rect;
use hayro_syntax::object::{Dict, Name, String as PdfString};

use super::PdfDocument;
use super::on_page::{annotations, place, rectangle, to_page};
use super::text::read_text;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Severity};

/// The kinds of annotations whose text is a comment. The text of others is no secret, such as the
/// description of a link, or can be seen on the page.
const KINDS: [&[u8]; 15] = [
    b"Text",
    b"Highlight",
    b"Underline",
    b"Squiggly",
    b"StrikeOut",
    b"Square",
    b"Circle",
    b"Line",
    b"Polygon",
    b"PolyLine",
    b"Ink",
    b"Stamp",
    b"Caret",
    b"FileAttachment",
    b"Redact",
];

/// Finds the comments on all pages, with who wrote them.
pub struct Comments;

impl Check<PdfDocument> for Comments {
    fn id(&self) -> CheckId {
        CheckId::Comments
    }

    fn run(&self, document: &PdfDocument, findings: &mut Findings) -> Result<(), CheckError> {
        for (page, number) in document.pdf().pages().iter().zip(1..) {
            for annotation in annotations(page) {
                let Some((text, author)) = comment(&annotation) else {
                    continue;
                };
                let area =
                    to_page(page).transform_rect_bbox(rectangle(&annotation).unwrap_or(Rect::ZERO));
                findings.add(Finding::Comment {
                    text,
                    author,
                    severity: Severity::Medium,
                    place: place(page, number, area),
                });
            }
        }
        Ok(())
    }
}

/// Returns the text of an annotation and who wrote it, if it is a comment.
fn comment(annotation: &Dict<'_>) -> Option<(String, Option<String>)> {
    let kind = annotation.get::<Name<'_>>(b"Subtype")?;
    if !KINDS.contains(&kind.as_ref()) {
        return None;
    }
    let text = |key: &[u8]| read_text(annotation.get::<PdfString<'_>>(key)?.as_bytes());
    Some((text(b"Contents")?, text(b"T")))
}
