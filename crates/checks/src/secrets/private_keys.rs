//! Finds private keys in the format of certificates and SSH.

use regex::bytes::Regex;

use super::hit::{Hit, Hits, What};
use crate::report::{SecretKind, Severity};

/// Finds private keys.
pub struct PrivateKeys(Regex);

impl PrivateKeys {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        // A key can end too early, as in a file that was cut off
        Regex::new(
            r"(?-u)-----BEGIN (?:[A-Z0-9]+ ){0,3}PRIVATE KEY(?: BLOCK)?-----((?:[^-]|-[^-]){40,})(?:-----END [A-Z0-9 ]+-----)?",
        )
        .map(Self)
    }

    /// Adds the keys in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for found in self.0.find_iter(text) {
            hits.add(Hit {
                start: found.start(),
                value: found.range(),
                kind: What::Secret(SecretKind::PrivateKey),
                name: None,
                severity: Severity::High,
            });
        }
    }
}
