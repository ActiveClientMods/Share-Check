//! Collects what the checks of one file find.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Finding, Gap, Secrets};
use crate::detect::FileKind;
use crate::registry::CheckId;

/// The most findings a report holds, so the window can always show them.
pub(crate) const MOST_FINDINGS: usize = 1000;

/// Collects findings while the checks of a file run.
#[derive(Debug, Default)]
pub struct Findings {
    /// What was found.
    found: Vec<Finding>,
    /// The checks that ran to their end.
    checked: Vec<CheckId>,
    /// What no check looked at.
    gaps: Vec<Gap>,
    /// The secrets that findings name by their number.
    secrets: Secrets,
}

impl Findings {
    /// Adds something that was found.
    pub fn add(&mut self, finding: Finding) {
        self.found.push(finding);
    }

    /// Returns whether the same property with the same value was already found. It is `false` for all other
    /// findings.
    pub fn has_property_of(&self, finding: &Finding) -> bool {
        let Finding::Property { name, value, .. } = finding else {
            return false;
        };
        self.found.iter().any(|known| {
            matches!(known, Finding::Property { name: known_name, value: known_value, .. }
                if known_name == name && known_value == value)
        })
    }

    /// Keeps a secret and returns the number that its finding needs.
    pub fn keep_secret(&mut self, secret: String) -> u32 {
        self.secrets.keep(secret)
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
    /// A file with pages has a `page_count`.
    ///
    /// Very many findings are cut, and the report says so.
    #[must_use]
    pub fn into_report(mut self, file_kind: FileKind, page_count: Option<u32>) -> Report {
        self.found.sort_by_key(Finding::severity);
        if self.found.len() > MOST_FINDINGS {
            self.found.truncate(MOST_FINDINGS);
            self.add_gap(Gap::FurtherFindings);
        }
        Report {
            file_kind,
            page_count,
            findings: self.found,
            checked: self.checked,
            not_checked: self.gaps,
            secrets: self.secrets,
        }
    }
}

/// What is known about a file after its check. It never says that a file is safe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Report {
    /// The kind of the file.
    pub file_kind: FileKind,
    /// How many pages it has. Files without pages have none.
    pub page_count: Option<u32>,
    /// What was found, with what matters most first.
    pub findings: Vec<Finding>,
    /// The checks that ran.
    pub checked: Vec<CheckId>,
    /// What no check looked at.
    pub not_checked: Vec<Gap>,
    /// The secrets that findings name by their number. They are left out wherever a report is sent, so
    /// the window can't get them by accident.
    #[serde(skip)]
    #[ts(skip)]
    pub secrets: Secrets,
}

#[cfg(test)]
mod tests {
    //! Tests how many findings a report holds.

    use super::*;
    use crate::report::{Cover, PageArea, PageSize, Place, Severity};

    /// Returns the report of a file with this many findings, of which only the last matters much.
    fn report_of(count: usize) -> Report {
        let mut findings = Findings::default();
        for number in 1..=count {
            let cover = if number == count {
                Cover::DarkShape
            } else {
                Cover::Image
            };
            findings.add(Finding::CoveredText {
                text: number.to_string(),
                cover,
                severity: cover.severity(),
                place: Place::Page {
                    page: 1,
                    area: PageArea {
                        left: 0.0,
                        top: 0.0,
                        width: 1.0,
                        height: 1.0,
                    },
                    page_size: PageSize {
                        width: 210.0,
                        height: 297.0,
                    },
                },
            });
        }
        findings.into_report(FileKind::Pdf, Some(1))
    }

    /// As many findings as fit.
    mod given_a_full_report {
        use super::*;

        #[test]
        fn when_it_is_finished_then_nothing_is_missing() {
            let report = report_of(MOST_FINDINGS);

            assert_eq!(report.findings.len(), MOST_FINDINGS);
            assert_eq!(report.not_checked, []);
        }
    }

    /// One finding more than fits.
    mod given_too_many_findings {
        use super::*;

        #[test]
        fn when_it_is_finished_then_the_most_important_stay_and_it_says_so() {
            let report = report_of(MOST_FINDINGS + 1);

            assert_eq!(report.findings.len(), MOST_FINDINGS);
            assert_eq!(report.findings[0].severity(), Severity::High);
            assert_eq!(report.not_checked, [Gap::FurtherFindings]);
        }
    }
}
