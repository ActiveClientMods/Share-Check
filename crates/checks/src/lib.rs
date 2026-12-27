//! Finds what a file would reveal. Knows nothing about the window or how files get here.

mod date;
mod detect;
mod error;
mod excel;
mod office;
mod pdf;
mod photo;
mod powerpoint;
mod properties;
mod read;
mod registry;
mod report;
mod secrets;
mod text;
mod word;
mod xml;
mod xmp;

use std::io::{Cursor, Read};
use std::path::Path;

use detect::Container;
pub use detect::FileKind;
pub use error::{CheckError, FailureKind};
pub use registry::CheckId;
pub use report::{
    ChangeKind, Concealment, Cover, Direction, Finding, Findings, Gap, PageArea, PageSize, Place,
    PropertyName, Report, RequestPart, SecretKind, Secrets, Severity, TextPart,
};

/// Checks the file at `path`.
///
/// # Errors
///
/// Fails when the file can't be read, is too large, isn't supported, is encrypted or is damaged.
pub fn check_file(path: &Path) -> Result<Report, CheckError> {
    let (start, content) = read::open_file(path, detect::START)?;
    match Container::detect(&start).ok_or(CheckError::Unsupported)? {
        Container::Text(encoding) => check_text(content, encoding),
        container => check_document(container, read::read_file(path)?),
    }
}

/// Checks the content of a file.
///
/// # Errors
///
/// Fails when the file isn't supported, is encrypted or is damaged.
pub fn check_bytes(content: Vec<u8>) -> Result<Report, CheckError> {
    match Container::detect(&content).ok_or(CheckError::Unsupported)? {
        Container::Text(encoding) => check_text(Cursor::new(content), encoding),
        container => check_document(container, content),
    }
}

/// Checks a log or another text. It can be of any size, as only parts of it are in memory.
///
/// # Errors
///
/// Fails when it can't be read or is damaged.
fn check_text(content: impl Read, encoding: secrets::Encoding) -> Result<Report, CheckError> {
    let (found, file_kind) = secrets::read_text(content, encoding)?;
    let findings = registry::run_all(registry::TEXT_CHECKS, &found)?;
    Ok(findings.into_report(file_kind, None))
}

/// Checks a file that has to be in memory as a whole.
///
/// # Errors
///
/// Fails when it isn't supported, is encrypted or is damaged.
fn check_document(container: Container, content: Vec<u8>) -> Result<Report, CheckError> {
    match container {
        Container::Pdf => {
            let document = pdf::PdfDocument::open(content)?;
            let findings = registry::run_all(registry::PDF_CHECKS, &document)?;
            Ok(findings.into_report(FileKind::Pdf, Some(document.page_count())))
        }
        Container::Image => {
            let photo = photo::Photo::read(&content)?;
            let mut findings = registry::run_all(registry::PHOTO_CHECKS, &photo)?;
            photo.add_gaps(&mut findings);
            Ok(findings.into_report(FileKind::Image, None))
        }
        Container::Zip => check_package(office::Package::open(content)?),
        Container::Compound if office::is_encrypted(&content) => Err(CheckError::Encrypted(None)),
        Container::Compound | Container::Text(_) => Err(CheckError::Unsupported),
    }
}

/// Checks an Office file.
///
/// # Errors
///
/// Fails when it is another kind of ZIP file, is damaged or unpacks to too much.
fn check_package(mut package: office::Package) -> Result<Report, CheckError> {
    let (main, content_type) = package.main_part()?.ok_or(CheckError::Unsupported)?;
    match office::OfficeKind::of(&content_type).ok_or(CheckError::Unsupported)? {
        office::OfficeKind::Word => {
            let document = word::WordDocument::read(&mut package, &main)?;
            let mut findings = registry::run_all(registry::WORD_CHECKS, &document)?;
            document.add_gaps(&mut findings);
            Ok(findings.into_report(FileKind::Word, None))
        }
        office::OfficeKind::Excel => {
            let workbook = excel::Workbook::read(&mut package, &main)?;
            let mut findings = registry::run_all(registry::EXCEL_CHECKS, &workbook)?;
            workbook.add_gaps(&mut findings);
            Ok(findings.into_report(FileKind::Excel, None))
        }
        office::OfficeKind::PowerPoint => {
            let presentation = powerpoint::Presentation::read(&mut package, &main)?;
            let mut findings = registry::run_all(registry::POWERPOINT_CHECKS, &presentation)?;
            presentation.add_gaps(&mut findings);
            Ok(findings.into_report(FileKind::PowerPoint, None))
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
    match Container::detect(&content) {
        Some(Container::Pdf) => pdf::draw_page(&pdf::PdfDocument::open(content)?, number),
        _ => Err(CheckError::Unsupported),
    }
}
