//! Checks files inside a file, such as photos in a document.

use std::collections::HashMap;

use crate::check_inside;
use crate::detect::{Container, START};
use crate::error::CheckError;
use crate::office::Package;
use crate::report::{Finding, Findings, Gap, Place, Severity};

/// How many files may be inside each other. A hostile file could go on for ever.
const DEEPEST: u32 = 3;

/// A file inside another one.
pub struct EmbeddedFile {
    /// Its name, if it has one.
    pub name: Option<String>,
    /// Where it is in the outer file.
    pub holder: Place,
    /// Its content.
    pub content: Vec<u8>,
}

/// Checks `file`, which is inside `depth` others, and adds what matters to `findings`. When it can't be
/// checked, the report says so.
///
/// What rarely matters is left out, such as the camera of a photo, and what is known about the outer file.
pub fn check_file(file: EmbeddedFile, depth: u32, findings: &mut Findings) {
    if depth >= DEEPEST {
        findings.add_gap(Gap::EmbeddedFiles);
        return;
    }
    // Why it fails doesn't matter here, only that nobody looked at it
    let Ok(report) = check_inside(file.content, depth + 1) else {
        findings.add_gap(Gap::EmbeddedFiles);
        return;
    };
    for finding in report.findings {
        if finding.severity() != Severity::Low && !findings.has_property_of(&finding) {
            findings.add(finding.inside(file.name.clone(), file.holder.clone()));
        }
    }
    for gap in report.not_checked {
        findings.add_gap(gap);
    }
}

/// Checks the images and files in an Office file, whose own parts are in `folder`. The `holders` say where
/// each is shown.
///
/// # Errors
///
/// Fails when one of them can't be unpacked.
pub fn check_parts(
    package: &mut Package,
    folder: &str,
    holders: &HashMap<String, Place>,
    depth: u32,
    findings: &mut Findings,
) -> Result<(), CheckError> {
    let files = format!("{folder}/embeddings/");
    let mut parts = package.parts_in(&files);
    parts.extend(package.parts_in(&format!("{folder}/media/")));
    for part in parts {
        let is_file = part.starts_with(&files);
        // Videos can be very large, and no check reads them
        if !is_file && !is_image(&package.read_start(&part, START)?) {
            findings.add_gap(Gap::EmbeddedFiles);
            continue;
        }
        let content = match package.read_bytes(&part) {
            Ok(content) => content.unwrap_or_default(),
            Err(CheckError::UnpacksTooLarge) => {
                findings.add_gap(Gap::EmbeddedFiles);
                break;
            }
            Err(cause) => return Err(cause),
        };
        let file = EmbeddedFile {
            name: part.rsplit('/').next().map(str::to_owned),
            holder: holders.get(&part).cloned().unwrap_or(Place::Document),
            content,
        };
        if is_file {
            findings.add(Finding::AttachedFile {
                name: file.name.clone(),
                severity: severity(&file.content),
                place: file.holder.clone(),
            });
        }
        check_file(file, depth, findings);
    }
    Ok(())
}

/// Returns whether a file that starts like this is an image that can be checked.
fn is_image(start: &[u8]) -> bool {
    matches!(Container::detect(start), Some(Container::Image))
}

/// Returns how much a file in an Office file matters. Each chart has a small table behind it, which only
/// holds the numbers of the chart. A whole workbook got there by copying a part of it.
fn severity(content: &[u8]) -> Severity {
    match count_sheets(content) {
        Ok(1) => Severity::Low,
        // What can't be read is no table of a chart
        Ok(_) | Err(_) => Severity::Medium,
    }
}

/// Returns how many sheets a workbook has. Other files have none.
///
/// # Errors
///
/// Fails when it is no Office file or is damaged.
fn count_sheets(content: &[u8]) -> Result<usize, CheckError> {
    let mut package = Package::open(content.to_vec())?;
    let Some((main, _)) = package.main_part()? else {
        return Ok(0);
    };
    let parts = package.relationships(&main)?;
    Ok(parts.iter().filter(|part| part.kind == "worksheet").count())
}
