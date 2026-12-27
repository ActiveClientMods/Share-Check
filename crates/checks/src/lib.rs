//! Finds what a file would reveal. Knows nothing about the window or how files get here.

mod date;
mod detect;
mod error;
mod pdf;
mod read;
mod registry;
mod report;
mod xmp;

use std::path::Path;

pub use detect::FileKind;
pub use error::{CheckError, FailureKind};
pub use registry::CheckId;
pub use report::{
    Cover, Finding, Findings, Gap, PageArea, PageSize, Place, PropertyName, Report, Severity,
};

/// Checks the file at `path`.
///
/// # Errors
///
/// Fails when the file can't be read, is too large, isn't supported, is encrypted or is damaged.
pub fn check_file(path: &Path) -> Result<Report, CheckError> {
    check_bytes(read::read_file(path)?)
}

/// Checks the content of a file.
///
/// # Errors
///
/// Fails when the file isn't supported, is encrypted or is damaged.
pub fn check_bytes(content: Vec<u8>) -> Result<Report, CheckError> {
    let kind = FileKind::detect(&content).ok_or(CheckError::Unsupported)?;
    match kind {
        FileKind::Pdf => {
            let document = pdf::PdfDocument::open(content)?;
            let findings = registry::run_all(registry::PDF_CHECKS, &document)?;
            Ok(findings.into_report(kind, Some(document.page_count())))
        }
    }
}

/// Draws a page of the file at `path` as viewers show it. The first page has the number 1. Returns a
/// PNG file.
///
/// # Errors
///
/// Fails when the file can't be read, has no pages that can be drawn, or not this one.
pub fn draw_page(path: &Path, number: u32) -> Result<Vec<u8>, CheckError> {
    let content = read::read_file(path)?;
    match FileKind::detect(&content).ok_or(CheckError::Unsupported)? {
        FileKind::Pdf => pdf::draw_page(&pdf::PdfDocument::open(content)?, number),
    }
}
