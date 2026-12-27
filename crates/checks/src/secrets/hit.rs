//! A place in a text that holds a secret or data about a person.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::report::{PersonalDataKind, SecretKind, Severity};

/// What is in a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A secret of this kind.
    Secret(SecretKind),
    /// Data about a person of this kind.
    Person(PersonalDataKind),
}

/// A place in a text that holds a secret or data about a person.
#[derive(Debug)]
pub struct Hit {
    /// Where the words start that show what this is, such as the name of a header.
    pub start: usize,
    /// Where the secret or the data itself is.
    pub value: Range<usize>,
    /// What it is.
    pub kind: What,
    /// How the file calls it, or whose it is.
    pub name: Option<String>,
    /// How much it matters.
    pub severity: Severity,
}

impl Hit {
    /// Returns a place that holds data about a person.
    pub fn of_person(kind: PersonalDataKind, value: Range<usize>) -> Self {
        Self {
            start: value.start,
            value,
            kind: What::Person(kind),
            name: None,
            severity: Severity::Medium,
        }
    }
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
