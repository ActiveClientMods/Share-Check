//! Finds hidden rows and columns.

use super::Workbook;
use super::workbook::Visibility;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};

/// Finds hidden rows and columns with something in them. On hidden sheets everything is hidden, which is
/// the task of another check.
pub struct HiddenCells;

impl Check<Workbook> for HiddenCells {
    fn id(&self) -> CheckId {
        CheckId::HiddenCells
    }

    fn run(&self, workbook: &Workbook, findings: &mut Findings) -> Result<(), CheckError> {
        for sheet in &workbook.sheets {
            if sheet.visibility != Visibility::Visible {
                continue;
            }
            for range in &sheet.cells.hidden {
                findings.add(Finding::HiddenCells {
                    text: range.sample.clone(),
                    direction: range.direction,
                    severity: Severity::High,
                    place: Place::Sheet {
                        name: sheet.name.clone(),
                        cells: Some(range.cells.clone()),
                    },
                });
            }
        }
        Ok(())
    }
}
