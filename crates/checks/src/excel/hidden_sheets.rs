//! Finds hidden sheets.

use super::Workbook;
use super::workbook::Visibility;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};

/// Finds sheets that Excel doesn't show, also those it doesn't even list as hidden.
pub struct HiddenSheets;

impl Check<Workbook> for HiddenSheets {
    fn id(&self) -> CheckId {
        CheckId::HiddenSheets
    }

    fn run(&self, workbook: &Workbook, findings: &mut Findings) -> Result<(), CheckError> {
        for sheet in &workbook.sheets {
            if sheet.visibility == Visibility::Visible {
                continue;
            }
            findings.add(Finding::HiddenSheet {
                // An empty sheet only tells its name
                severity: if sheet.cells.sample.is_some() {
                    Severity::High
                } else {
                    Severity::Low
                },
                text: sheet.cells.sample.clone(),
                is_very_hidden: sheet.visibility == Visibility::VeryHidden,
                place: Place::Sheet {
                    name: sheet.name.clone(),
                    cells: None,
                },
            });
        }
        Ok(())
    }
}
