//! A place in a text that holds a secret.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::report::{SecretKind, Severity};

/// A place in a text that holds a secret.
#[derive(Debug)]
pub struct Hit {
    /// Where the words start that show that this is a secret, such as the name of a header.
    pub start: usize,
    /// Where the secret itself is.
    pub value: Range<usize>,
    /// What it is for.
    pub kind: SecretKind,
    /// How the file calls it, or whose it is.
    pub name: Option<String>,
    /// How much it matters.
    pub severity: Severity,
}

/// Places that don't overlap. Of two that do, the one that was added first stays.
#[derive(Default)]
pub struct Hits(BTreeMap<usize, Hit>);

impl Hits {
    /// Adds a place unless a part of it is known already.
    pub fn add(&mut self, hit: Hit) {
        let last_before_end = self.0.range(..hit.value.end).next_back();
        if last_before_end.is_none_or(|(_, known)| known.value.end <= hit.value.start) {
            self.0.insert(hit.value.start, hit);
        }
    }

    /// Returns the places in their order in the text.
    pub fn into_sorted(self) -> impl Iterator<Item = Hit> {
        self.0.into_values()
    }
}
