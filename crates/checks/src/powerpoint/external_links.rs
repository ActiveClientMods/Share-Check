//! Finds links to other files.

use super::Presentation;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Severity};
use crate::text::tidy;

/// Finds the files that links, charts and images on slides lead to. Their paths tell names of users,
/// customers and servers.
pub struct ExternalLinks;

impl Check<Presentation> for ExternalLinks {
    fn id(&self) -> CheckId {
        CheckId::ExternalLinks
    }

    fn run(&self, presentation: &Presentation, findings: &mut Findings) -> Result<(), CheckError> {
        for slide in &presentation.slides {
            for target in &slide.linked_files {
                if let Some(target) = tidy(target) {
                    findings.add(Finding::ExternalLink {
                        target,
                        severity: Severity::Medium,
                        place: slide.place(None),
                    });
                }
            }
        }
        Ok(())
    }
}
