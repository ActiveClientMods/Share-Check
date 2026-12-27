//! Finds where a photo was taken.

use super::Photo;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};

/// Finds the place on the earth that phones write into their photos.
pub struct Location;

impl Check<Photo> for Location {
    fn id(&self) -> CheckId {
        CheckId::Location
    }

    fn run(&self, photo: &Photo, findings: &mut Findings) -> Result<(), CheckError> {
        if let Some(coordinates) = photo.coordinates {
            findings.add(Finding::Location {
                latitude: coordinates.latitude,
                longitude: coordinates.longitude,
                severity: Severity::High,
                place: Place::Document,
            });
        }
        Ok(())
    }
}
