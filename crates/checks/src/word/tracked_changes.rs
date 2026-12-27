//! Finds changes that Word keeps, above all deleted text.

use std::cell::LazyCell;

use super::WordDocument;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place};
use crate::text::tidy;

/// Finds deleted, inserted and moved text whose change was not accepted yet.
pub struct TrackedChanges;

impl Check<WordDocument> for TrackedChanges {
    fn id(&self) -> CheckId {
        CheckId::TrackedChanges
    }

    fn run(&self, document: &WordDocument, findings: &mut Findings) -> Result<(), CheckError> {
        for paragraph in &document.paragraphs {
            let place = LazyCell::new(|| paragraph.place());
            for piece in &paragraph.pieces {
                if let (Some(change), Some(text)) = (&piece.change, tidy(&piece.text)) {
                    findings.add(Finding::TrackedChange {
                        text,
                        change: change.kind,
                        author: change.author.clone(),
                        severity: change.kind.severity(),
                        place: Place::clone(&place),
                    });
                }
            }
        }
        Ok(())
    }
}
