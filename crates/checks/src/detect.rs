//! Tells the kind of a file by its content. Names can be wrong.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::office::COMPOUND_FILE;
use crate::photo::{JPEG_START, PNG_START, is_heif};
use crate::secrets::Encoding;

/// How much of a file has to be known to tell its kind, in bytes.
pub const START: usize = 8 * 1024;

/// How far into the file the header of a PDF may start. Readers accept some bytes in front of it.
const PDF_HEADER_RANGE: usize = 1024;

/// A kind of file that can be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FileKind {
    /// A PDF document.
    Pdf,
    /// A Word document.
    Word,
    /// An Excel workbook.
    Excel,
    /// A PowerPoint presentation.
    PowerPoint,
    /// A photo or another image.
    Image,
    /// Web requests that a browser recorded, in the format HAR.
    WebRequests,
    /// A log or another text.
    Text,
}

/// How the content of a file is packed. Several kinds of files can share this.
#[derive(Clone, Copy)]
pub enum Container {
    /// A PDF document.
    Pdf,
    /// A ZIP file, as newer Office files are.
    Zip,
    /// The older kind of Office file.
    Compound,
    /// A JPEG, PNG, HEIC or AVIF file.
    Image,
    /// A text with this encoding.
    Text(Encoding),
}

impl Container {
    /// Tells it by the first [`START`] bytes of the file. More of it can be given.
    pub fn detect(content: &[u8]) -> Option<Self> {
        let content = &content[..content.len().min(START)];
        if content.starts_with(b"PK\x03\x04") {
            return Some(Self::Zip);
        }
        if content.starts_with(COMPOUND_FILE) {
            return Some(Self::Compound);
        }
        if content.starts_with(JPEG_START) || content.starts_with(PNG_START) || is_heif(content) {
            return Some(Self::Image);
        }
        let is_pdf = content[..content.len().min(PDF_HEADER_RANGE)]
            .windows(b"%PDF-".len())
            .any(|bytes| bytes == b"%PDF-");
        if is_pdf {
            return Some(Self::Pdf);
        }
        Encoding::detect(content).map(Self::Text)
    }
}
