//! Finds the properties of Word documents.

use super::WordDocument;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place};

/// Finds who made the document, for which company, with what and when.
pub struct Properties;

impl Check<WordDocument> for Properties {
    fn id(&self) -> CheckId {
        CheckId::Properties
    }

    fn run(&self, document: &WordDocument, findings: &mut Findings) -> Result<(), CheckError> {
        for (name, value) in &document.properties {
            findings.add(Finding::Property {
                severity: name.severity(),
                name: name.clone(),
                value: value.clone(),
                place: Place::Document,
            });
        }
        Ok(())
    }
}
