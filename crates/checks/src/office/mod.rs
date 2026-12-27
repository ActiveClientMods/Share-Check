//! What Word, Excel and PowerPoint files have in common.

mod package;
mod properties;

pub use package::{Package, Relationship};
pub use properties::read_properties;

/// A kind of Office file that can be checked.
pub enum OfficeKind {
    /// A Word document.
    Word,
    /// An Excel workbook.
    Excel,
    /// A PowerPoint presentation.
    PowerPoint,
}

impl OfficeKind {
    /// Tells the kind of a file by the content type of its main part.
    pub fn of(content_type: &str) -> Option<Self> {
        // Files with macros and templates have their own types
        let is_one_of = |names: [&str; 2]| names.iter().any(|name| content_type.contains(name));
        if is_one_of(["wordprocessingml.", "ms-word."]) {
            return Some(Self::Word);
        }
        if is_one_of(["presentationml.", "ms-powerpoint."]) {
            return Some(Self::PowerPoint);
        }
        // There is also a kind of Excel files without XML, which can't be read
        (is_one_of(["spreadsheetml.", "ms-excel."]) && content_type.ends_with("+xml"))
            .then_some(Self::Excel)
    }
}

/// The first bytes of the older kind of Office file. An encrypted new one is packed into it.
pub const COMPOUND_FILE: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// Returns whether an older kind of Office file is a new one with a password around it.
pub fn is_encrypted(content: &[u8]) -> bool {
    let name: Vec<u8> = "EncryptedPackage"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    content.windows(name.len()).any(|bytes| bytes == name)
}
