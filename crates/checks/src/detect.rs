//! Tells the kind of a file by its content. Names can be wrong.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How far into the file the header of a PDF may start. Readers accept some bytes in front of it.
const PDF_HEADER_RANGE: usize = 1024;

/// A kind of file that can be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FileKind {
    /// A PDF document.
    Pdf,
}

impl FileKind {
    /// Returns the kind of a file with this content, if it is one that can be checked.
    #[must_use]
    pub fn detect(content: &[u8]) -> Option<Self> {
        let start = &content[..content.len().min(PDF_HEADER_RANGE)];
        start
            .windows(b"%PDF-".len())
            .any(|bytes| bytes == b"%PDF-")
            .then_some(Self::Pdf)
    }
}
