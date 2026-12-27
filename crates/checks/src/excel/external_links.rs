//! Finds links to other files.

use super::Workbook;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};
use crate::text::tidy;

/// Finds the files that formulas and links of the workbook lead to. Their paths tell names of users,
/// customers and servers.
pub struct ExternalLinks;

impl Check<Workbook> for ExternalLinks {
    fn id(&self) -> CheckId {
        CheckId::ExternalLinks
    }

    fn run(&self, workbook: &Workbook, findings: &mut Findings) -> Result<(), CheckError> {
        for target in &workbook.linked_files {
            if let Some(target) = tidy(target) {
                findings.add(Finding::ExternalLink {
                    target,
                    severity: Severity::Medium,
                    place: Place::Document,
                });
            }
        }
        Ok(())
    }
}
