//! Finds text that Word doesn't show.

use std::cell::LazyCell;

use super::WordDocument;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};
use crate::text::tidy;

/// Finds text that someone marked as hidden. Tracked changes are the task of another check.
pub struct HiddenText;

impl Check<WordDocument> for HiddenText {
    fn id(&self) -> CheckId {
        CheckId::HiddenText
    }

    fn run(&self, document: &WordDocument, findings: &mut Findings) -> Result<(), CheckError> {
        for paragraph in &document.paragraphs {
            let place = LazyCell::new(|| paragraph.place());
            for piece in &paragraph.pieces {
                if piece.is_hidden
                    && piece.change.is_none()
                    && let Some(text) = tidy(&piece.text)
                {
                    findings.add(Finding::HiddenText {
                        text,
                        severity: Severity::High,
                        place: Place::clone(&place),
                    });
                }
            }
        }
        Ok(())
    }
}
