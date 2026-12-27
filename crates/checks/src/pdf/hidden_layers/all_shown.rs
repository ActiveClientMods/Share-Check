//! Makes a copy of a document in memory that shows all of its layers.

use std::io::Write as _;

use regex::bytes::Regex;

use crate::pdf::PdfDocument;

/// Returns a copy of `document` without the settings of its layers, so all of them are shown. Returns `None`
/// when that isn't possible.
///
/// A PDF can be changed by adding to its end. The addition has a new first object, which knows the pages but
/// no layers.
pub fn with_all_layers(document: &PdfDocument) -> Option<PdfDocument> {
    let content = document.pdf().data().as_ref();
    // The addition would need the key of an encrypted document
    if find_last(r"/(Encrypt)\b", content).is_some() {
        return None;
    }
    let last_table = String::from_utf8_lossy(find_last(r"startxref\s+(\d+)", content)?);
    let first = document.pdf().xref().root_id();
    let pages = document.catalog()?.get_ref(b"Pages")?;

    let mut copy = content.to_vec();
    copy.push(b'\n');
    let object = copy.len();
    let (number, version) = (first.obj_number, first.gen_number);
    write!(
        copy,
        "{number} {version} obj\n<< /Type /Catalog /Pages {} {} R >>\nendobj\n",
        pages.obj_number, pages.gen_number
    )
    .ok()?;
    let table = copy.len();
    write!(
        copy,
        "xref\n{number} 1\n{object:010} {version:05} n \n\
         trailer\n<< /Size {} /Root {number} {version} R /Prev {last_table} >>\n\
         startxref\n{table}\n%%EOF\n",
        number.checked_add(1)?
    )
    .ok()?;

    let copy = PdfDocument::open(copy).ok()?;
    (copy.page_count() == document.page_count() && !copy.has_layers()).then_some(copy)
}

/// Returns the group of the last match of `pattern`.
fn find_last<'a>(pattern: &str, content: &'a [u8]) -> Option<&'a [u8]> {
    let found = Regex::new(pattern).ok()?.captures_iter(content).last()?;
    Some(found.get(1)?.as_bytes())
}
