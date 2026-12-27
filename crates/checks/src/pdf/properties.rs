//! Finds the properties of a document, which viewers only show in a window of its own.

use hayro_syntax::object::{Dict, ObjectIdentifier, Stream, String as PdfString};

use super::PdfDocument;
use super::text::read_text;
use crate::error::CheckError;
use crate::properties::{custom_name, from_xmp, readable};
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Gap, Place, PropertyName};
use crate::xml::decode_xml;
use crate::xmp::read_xmp;

/// Finds who made the document, with what, when, and what else its properties tell.
pub struct Properties;

impl Check<PdfDocument> for Properties {
    fn id(&self) -> CheckId {
        CheckId::Properties
    }

    fn run(&self, document: &PdfDocument, findings: &mut Findings) -> Result<(), CheckError> {
        let mut properties = info(document).as_ref().map(read_info).unwrap_or_default();
        if let Some(packet) = document
            .catalog()
            .and_then(|catalog| catalog.get::<Stream<'_>>(b"Metadata"))
        {
            let mut entries = Vec::new();
            let is_read = packet.decoded().is_ok_and(|packet| {
                read_xmp(&decode_xml(packet.into_owned()), &mut entries).is_ok()
            });
            if !is_read {
                findings.add_gap(Gap::UnreadableProperties);
            }
            properties.extend(entries.into_iter().filter_map(from_xmp));
        }
        // Most programs write the same properties in both places
        properties.sort();
        properties.dedup();
        for (name, value) in properties {
            findings.add(Finding::Property {
                severity: name.severity(),
                name,
                value,
                place: Place::Document,
            });
        }
        Ok(())
    }
}

/// Returns the older list of properties.
///
/// The parser only gives access to the usual ones. So this looks for the number of the list in the file,
/// which is never compressed. The last one belongs to the newest version of the document.
fn info(document: &PdfDocument) -> Option<Dict<'_>> {
    const KEY: &[u8] = b"/Info";
    let mut content: &[u8] = document.pdf().data().as_ref();
    while let Some(start) = content.windows(KEY.len()).rposition(|bytes| bytes == KEY) {
        let list = reference(&content[start + KEY.len()..])
            .and_then(|id| document.pdf().xref().get::<Dict<'_>>(id));
        if list.is_some() {
            return list;
        }
        content = &content[..start];
    }
    None
}

/// Reads the number of an object, such as `12 0 R`.
fn reference(content: &[u8]) -> Option<ObjectIdentifier> {
    let start = String::from_utf8_lossy(&content[..content.len().min(32)]);
    let mut parts = start.split_ascii_whitespace();
    let id = ObjectIdentifier::new(parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    parts.next()?.starts_with('R').then_some(id)
}

/// Returns the names and values in the older list of properties.
fn read_info(list: &Dict<'_>) -> Vec<(PropertyName, String)> {
    list.keys()
        .filter_map(|key| {
            let value = read_text(list.get::<PdfString<'_>>(&key)?.as_bytes())?;
            let name = match key.as_ref() {
                b"Title" => PropertyName::Title,
                b"Author" => PropertyName::Author,
                b"Subject" => PropertyName::Subject,
                b"Keywords" => PropertyName::Keywords,
                b"Creator" | b"Producer" => PropertyName::Program,
                b"CreationDate" => PropertyName::Created,
                b"ModDate" => PropertyName::Changed,
                key => custom_name(&String::from_utf8_lossy(key))?,
            };
            Some((name, readable(value)))
        })
        .collect()
}
