//! Collects what the checks of one file find.

use serde::Serialize;
use ts_rs::TS;

use super::{Finding, Gap};
use crate::detect::FileKind;
use crate::registry::CheckId;

/// Collects findings while the checks of a file run.
#[derive(Debug, Default)]
pub struct Findings {
    /// What was found.
    found: Vec<Finding>,
    /// The checks that ran to their end.
    checked: Vec<CheckId>,
    /// What no check looked at.
    gaps: Vec<Gap>,
}

impl Findings {
    /// Adds something that was found.
    pub fn add(&mut self, finding: Finding) {
        self.found.push(finding);
    }

    /// Adds something no check looks at. Adding it again changes nothing.
    pub fn add_gap(&mut self, gap: Gap) {
        if !self.gaps.contains(&gap) {
            self.gaps.push(gap);
        }
    }

    /// Notes that a check ran to its end.
    pub fn mark_checked(&mut self, check: CheckId) {
        self.checked.push(check);
    }

    /// Returns the finished report of a file of this kind, with the findings that matter most first.
    #[must_use]
    pub fn into_report(mut self, file_kind: FileKind) -> Report {
        self.found.sort_by_key(Finding::severity);
        Report {
            file_kind,
            findings: self.found,
            checked: self.checked,
            not_checked: self.gaps,
        }
    }
}

/// What is known about a file after its check. It never says that a file is safe.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Report {
    /// The kind of the file.
    pub file_kind: FileKind,
    /// What was found, with what matters most first.
    pub findings: Vec<Finding>,
    /// The checks that ran.
    pub checked: Vec<CheckId>,
    /// What no check looked at.
    pub not_checked: Vec<Gap>,
}
