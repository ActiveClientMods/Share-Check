//! Collects the secrets of a file, and the data about people in it.

use std::collections::HashMap;

use super::hit::{Hit, What};
use super::slice;
use crate::report::{Finding, Findings, Gap, MOST_FINDINGS, Place, SecretKind, Severity};
use crate::text::{cut, excerpt};

/// The most letters of a value that are kept.
const LONGEST_SECRET: usize = 4000;

/// The most places that are kept for a value. The others are only counted.
const MOST_PLACES: usize = 20;

/// The secrets of a file and the data about people in it. A value that is there many times is one with many
/// places.
#[derive(Default)]
pub struct FoundInText {
    /// The values in the order they were found.
    list: Vec<FoundValue>,
    /// Where in the list a value is. Cookies count as the same only when they have the same name.
    known: HashMap<(Option<String>, String), usize>,
    /// How many values there are, counted by whether they are secrets and by severity.
    counts: HashMap<(bool, Severity), usize>,
    /// What was left out.
    pub gaps: Vec<Gap>,
}

/// A secret or data about a person, and where it is.
struct FoundValue {
    /// The value itself.
    value: String,
    /// What it is.
    kind: What,
    /// How the file calls it.
    name: Option<String>,
    /// How much it matters.
    severity: Severity,
    /// The first places.
    places: Vec<Place>,
    /// How often it is there.
    count: u32,
}

impl FoundInText {
    /// Adds a value that is in `text`, at this place of the file.
    pub fn add(&mut self, text: &[u8], hit: Hit, place: Place) {
        let Some(value) = cut(&slice(text, &hit.value), LONGEST_SECRET) else {
            return;
        };
        let name = hit.name.as_deref().and_then(excerpt);
        let cookie_name = name
            .clone()
            .filter(|_| hit.kind == What::Secret(SecretKind::Cookie));
        let key = (cookie_name, value);
        if let Some(known) = self
            .known
            .get(&key)
            .and_then(|index| self.list.get_mut(*index))
        {
            // The most important severity is the smallest
            known.severity = known.severity.min(hit.severity);
            known.count = known.count.saturating_add(1);
            if known.places.len() < MOST_PLACES {
                known.places.push(place);
            }
            return;
        }
        // Data about people must not take the place of secrets
        let is_secret = matches!(hit.kind, What::Secret(_));
        let count = self.counts.entry((is_secret, hit.severity)).or_default();
        if *count == MOST_FINDINGS {
            // The report would leave it out anyway, and a large log can have millions
            self.gaps.push(Gap::FurtherFindings);
            self.gaps.dedup();
            return;
        }
        *count += 1;
        let value = key.1.clone();
        self.known.insert(key, self.list.len());
        self.list.push(FoundValue {
            value,
            kind: hit.kind,
            name,
            severity: hit.severity,
            places: vec![place],
            count: 1,
        });
    }

    /// Adds a finding for each secret, which only has it masked.
    pub fn report_secrets(&self, findings: &mut Findings) {
        for found in &self.list {
            let (What::Secret(secret), Some((place, further_places))) =
                (found.kind, found.places.split_first())
            else {
                continue;
            };
            let number = findings.keep_secret(found.value.clone());
            findings.add(Finding::Secret {
                secret,
                name: found.name.clone(),
                masked: secret.mask(&found.value),
                number,
                severity: found.severity,
                place: place.clone(),
                further_places: further_places.to_vec(),
                count: found.count,
            });
        }
    }

    /// Adds a finding for each email address, phone number and account number.
    pub fn report_personal_data(&self, findings: &mut Findings) {
        for found in &self.list {
            let (What::Person(data), Some((place, further_places))) =
                (found.kind, found.places.split_first())
            else {
                continue;
            };
            findings.add(Finding::PersonalData {
                data,
                text: found.value.clone(),
                severity: found.severity,
                place: place.clone(),
                further_places: further_places.to_vec(),
                count: found.count,
            });
        }
    }
}
