//! Finds the notes of speakers.

use super::Presentation;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Severity};
use crate::text::tidy;

/// Finds what speakers wrote below their slides, also below hidden ones.
pub struct SpeakerNotes;

impl Check<Presentation> for SpeakerNotes {
    fn id(&self) -> CheckId {
        CheckId::SpeakerNotes
    }

    fn run(&self, presentation: &Presentation, findings: &mut Findings) -> Result<(), CheckError> {
        for slide in &presentation.slides {
            if let Some(text) = tidy(&slide.notes) {
                findings.add(Finding::SpeakerNotes {
                    text,
                    severity: Severity::Medium,
                    place: slide.place(None),
                });
            }
        }
        Ok(())
    }
}
