//! Finds objects on slides that people don't see.

use super::Presentation;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Concealment, Finding, Findings, Severity};
use crate::text::{excerpt, tidy};

/// Finds texts, images and other objects that are switched off or lie beside their slide. On hidden slides
/// everything is hidden, which is the task of another check.
pub struct HiddenObjects;

impl Check<Presentation> for HiddenObjects {
    fn id(&self) -> CheckId {
        CheckId::HiddenObjects
    }

    fn run(&self, presentation: &Presentation, findings: &mut Findings) -> Result<(), CheckError> {
        for slide in &presentation.slides {
            if slide.content.is_hidden {
                continue;
            }
            for object in &slide.content.concealed {
                let text = tidy(&object.text);
                findings.add(Finding::HiddenObject {
                    severity: match object.reason {
                        Concealment::Hidden if text.is_some() => Severity::High,
                        Concealment::Hidden | Concealment::BesideSlide => Severity::Medium,
                    },
                    text: text.or_else(|| tidy(&object.description)),
                    reason: object.reason,
                    place: slide.place(excerpt(&object.name)),
                });
            }
        }
        Ok(())
    }
}
