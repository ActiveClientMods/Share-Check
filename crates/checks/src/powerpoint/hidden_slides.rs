//! Finds hidden slides.

use super::Presentation;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Severity};
use crate::text::sample;

/// Finds slides that PowerPoint leaves out of the show.
pub struct HiddenSlides;

impl Check<Presentation> for HiddenSlides {
    fn id(&self) -> CheckId {
        CheckId::HiddenSlides
    }

    fn run(&self, presentation: &Presentation, findings: &mut Findings) -> Result<(), CheckError> {
        for slide in &presentation.slides {
            if !slide.content.is_hidden {
                continue;
            }
            let text = sample(&slide.content.text);
            findings.add(Finding::HiddenSlide {
                severity: if text.is_some() {
                    Severity::High
                } else {
                    Severity::Medium
                },
                text,
                place: slide.place(None),
            });
        }
        Ok(())
    }
}
