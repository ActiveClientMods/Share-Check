//! An open PDF document.

use hayro_syntax::object::Dict;
use hayro_syntax::{LoadPdfError, Pdf};

use crate::error::CheckError;

/// A PDF document that could be opened.
pub struct PdfDocument {
    /// The document as the parser sees it.
    pdf: Pdf,
}

impl PdfDocument {
    /// Opens a document from the content of its file.
    ///
    /// # Errors
    ///
    /// Fails when the document is encrypted with a password or has no readable pages.
    pub fn open(content: Vec<u8>) -> Result<Self, CheckError> {
        match Pdf::new(content) {
            Ok(pdf) if pdf.pages().is_empty() => {
                Err(CheckError::Damaged(LoadPdfError::Invalid.into()))
            }
            Ok(pdf) => Ok(Self { pdf }),
            Err(cause @ LoadPdfError::Decryption(_)) => {
                Err(CheckError::Encrypted(Some(cause.into())))
            }
            Err(cause @ LoadPdfError::Invalid) => Err(CheckError::Damaged(cause.into())),
        }
    }

    /// Returns the document as the parser sees it.
    pub fn pdf(&self) -> &Pdf {
        &self.pdf
    }

    /// Returns how many pages the document has.
    pub fn page_count(&self) -> u32 {
        u32::try_from(self.pdf.pages().len()).unwrap_or(u32::MAX)
    }

    /// Returns whether the document has layers, which can be switched off.
    pub fn has_layers(&self) -> bool {
        self.catalog()
            .is_some_and(|catalog| catalog.contains_key(b"OCProperties"))
    }

    /// Returns the part of the document that leads to all others.
    pub fn catalog(&self) -> Option<Dict<'_>> {
        let xref = self.pdf.xref();
        xref.get(xref.root_id())
    }
}
