//! Which checks run for which kind of file. A new check needs a file of its own and a line here.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::CheckError;
use crate::excel::{self, Workbook};
use crate::pdf::{self, AttachedFiles, Comments, CoveredText, HiddenLayers, PdfDocument};
use crate::photo::{Location, Photo};
use crate::powerpoint::{self, Presentation};
use crate::properties::Properties;
use crate::report::Findings;
use crate::secrets::{FoundInText, PersonalData, Secrets};
use crate::word::{self, WordDocument};

/// One kind of check on one kind of document.
pub trait Check<D>: Sync {
    /// Returns which check this is.
    fn id(&self) -> CheckId;

    /// Looks through `document` and adds what it finds to `findings`.
    ///
    /// # Errors
    ///
    /// Fails when the document turns out to be unreadable.
    fn run(&self, document: &D, findings: &mut Findings) -> Result<(), CheckError>;
}

/// The checks there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CheckId {
    /// Text under bars, other shapes and images, or only marked for removal.
    CoveredText,
    /// Text and images on layers that are switched off.
    HiddenLayers,
    /// Deleted, inserted and moved text that Word keeps.
    TrackedChanges,
    /// Text that is marked as hidden.
    HiddenText,
    /// Sheets that are hidden.
    HiddenSheets,
    /// Rows and columns that are hidden.
    HiddenCells,
    /// Slides that are hidden.
    HiddenSlides,
    /// What speakers wrote below their slides.
    SpeakerNotes,
    /// Objects that are hidden or lie beside their slide.
    HiddenObjects,
    /// Where a photo was taken.
    Location,
    /// Links to other files.
    ExternalLinks,
    /// Comments, also those behind highlights and drawings.
    Comments,
    /// Files inside the file.
    AttachedFiles,
    /// Photos and files inside the file, which are checked like others.
    EmbeddedFiles,
    /// The properties of the document, such as its author.
    Properties,
    /// Tokens, passwords, cookies and other secrets.
    Secrets,
    /// Email addresses, phone numbers and account numbers.
    PersonalData,
}

/// The checks of PDF documents.
pub const PDF_CHECKS: &[&dyn Check<PdfDocument>] = &[
    &CoveredText,
    &HiddenLayers,
    &Comments,
    &AttachedFiles,
    &pdf::Properties,
];

/// The checks of Word documents.
pub const WORD_CHECKS: &[&dyn Check<WordDocument>] = &[
    &word::TrackedChanges,
    &word::HiddenText,
    &word::Comments,
    &Properties,
];

/// The checks of Excel workbooks.
pub const EXCEL_CHECKS: &[&dyn Check<Workbook>] = &[
    &excel::HiddenSheets,
    &excel::HiddenCells,
    &excel::Comments,
    &excel::ExternalLinks,
    &Properties,
];

/// The checks of PowerPoint presentations.
pub const POWERPOINT_CHECKS: &[&dyn Check<Presentation>] = &[
    &powerpoint::HiddenSlides,
    &powerpoint::HiddenObjects,
    &powerpoint::SpeakerNotes,
    &powerpoint::Comments,
    &powerpoint::ExternalLinks,
    &Properties,
];

/// The checks of photos and other images.
pub const PHOTO_CHECKS: &[&dyn Check<Photo>] = &[&Location, &Properties];

/// The checks of logs, other texts and recorded web requests.
pub const TEXT_CHECKS: &[&dyn Check<FoundInText>] = &[&Secrets];

/// The checks of the same files when data about people is searched for too.
pub const TEXT_CHECKS_WITH_PEOPLE: &[&dyn Check<FoundInText>] = &[&Secrets, &PersonalData];

/// Runs `checks` on `document` and returns what they found.
///
/// # Errors
///
/// Fails when a check fails.
pub fn run_all<D>(checks: &[&dyn Check<D>], document: &D) -> Result<Findings, CheckError> {
    let mut findings = Findings::default();
    for check in checks {
        check.run(document, &mut findings)?;
        findings.mark_checked(check.id());
    }
    Ok(findings)
}
