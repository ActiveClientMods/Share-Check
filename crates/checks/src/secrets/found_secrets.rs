//! Collects the secrets of a file.

use std::collections::HashMap;

use super::hit::Hit;
use super::slice;
use crate::report::{Finding, Findings, Gap, MOST_FINDINGS, Place, SecretKind, Severity};
use crate::text::{cut, excerpt};

/// The most letters of a secret that are kept.
const LONGEST_SECRET: usize = 4000;

/// The most places that are kept for a secret. The others are only counted.
const MOST_PLACES: usize = 20;

/// The secrets of a file. One that is there many times is one secret with many places.
#[derive(Default)]
pub struct FoundSecrets {
    /// The secrets in the order they were found.
    list: Vec<FoundSecret>,
    /// Where in the list a secret is. Cookies count as the same only when they have the same name.
    known: HashMap<(Option<String>, String), usize>,
    /// How many secrets of each severity there are.
    counts: HashMap<Severity, usize>,
    /// What was left out.
    pub gaps: Vec<Gap>,
}

/// A secret and where it is.
struct FoundSecret {
    /// The secret itself.
    value: String,
    /// What it is for.
    kind: SecretKind,
    /// How the file calls it.
    name: Option<String>,
    /// How much it matters.
    severity: Severity,
    /// The first places.
    places: Vec<Place>,
    /// How often it is there.
    count: u32,
}

impl FoundSecrets {
    /// Adds a secret that is in `text`, at this place of the file.
    pub fn add(&mut self, text: &[u8], hit: Hit, place: Place) {
        let Some(value) = cut(&slice(text, &hit.value), LONGEST_SECRET) else {
            return;
        };
        let name = hit.name.as_deref().and_then(excerpt);
        let cookie_name = name.clone().filter(|_| hit.kind == SecretKind::Cookie);
        let key = (cookie_name, value);
        if let Some(secret) = self
            .known
            .get(&key)
            .and_then(|index| self.list.get_mut(*index))
        {
            // The most important severity is the smallest
            secret.severity = secret.severity.min(hit.severity);
            secret.count = secret.count.saturating_add(1);
            if secret.places.len() < MOST_PLACES {
                secret.places.push(place);
            }
            return;
        }
        let count = self.counts.entry(hit.severity).or_default();
        if *count == MOST_FINDINGS {
            // The report would leave it out anyway, and a large log can have millions
            self.gaps.push(Gap::FurtherFindings);
            self.gaps.dedup();
            return;
        }
        *count += 1;
        let value = key.1.clone();
        self.known.insert(key, self.list.len());
        self.list.push(FoundSecret {
            value,
            kind: hit.kind,
            name,
            severity: hit.severity,
            places: vec![place],
            count: 1,
        });
    }

    /// Adds a finding for each secret, which only has it masked.
    pub fn report(&self, findings: &mut Findings) {
        for secret in &self.list {
            let mut places = secret.places.iter().cloned();
            let Some(place) = places.next() else {
                continue;
            };
            let number = findings.keep_secret(secret.value.clone());
            findings.add(Finding::Secret {
                secret: secret.kind,
                name: secret.name.clone(),
                masked: secret.kind.mask(&secret.value),
                number,
                severity: secret.severity,
                place,
                further_places: places.collect(),
                count: secret.count,
            });
        }
    }
}
