//! Looks for secrets of all kinds in a text, and for data about people.

use super::formats::Formats;
use super::headers::Headers;
use super::hit::{Hit, Hits};
use super::named::Names;
use super::people::People;
use super::private_keys::PrivateKeys;
use crate::Options;
use crate::error::CheckError;

/// Looks for secrets of all kinds in a text.
pub struct Scanner {
    /// Finds private keys.
    private_keys: PrivateKeys,
    /// Finds the headers of web requests.
    headers: Headers,
    /// Finds secrets by how they look.
    formats: Formats,
    /// Finds secrets by their names.
    names: Names,
    /// Finds data about people, if it is searched for.
    people: Option<People>,
}

impl Scanner {
    /// Prepares the search. It takes a moment, so one is used for the whole file.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new(options: Options) -> Result<Self, CheckError> {
        let build = || -> Result<Self, regex::Error> {
            Ok(Self {
                private_keys: PrivateKeys::new()?,
                headers: Headers::new()?,
                formats: Formats::new()?,
                names: Names::new()?,
                people: options.personal_data.then(People::new).transpose()?,
            })
        };
        build().map_err(|cause| CheckError::Pattern(cause.into()))
    }

    /// Returns the secrets and the data about people in `text`, in their order.
    pub fn find_all(&self, text: &[u8]) -> impl Iterator<Item = Hit> + use<> {
        let mut hits = Hits::default();
        // What says most about a secret comes first
        self.private_keys.find(text, &mut hits);
        self.headers.find(text, &mut hits);
        self.formats.find(text, &mut hits);
        self.names.find(text, &mut hits);
        if let Some(people) = &self.people {
            people.find(text, &mut hits);
        }
        hits.into_sorted()
    }

    /// Returns only the secrets in `text` that can be told by how they look. Pages and programs are full
    /// of names such as `password` and of the addresses of their authors, but these secrets are real there too.
    pub fn find_certain(&self, text: &[u8]) -> impl Iterator<Item = Hit> + use<> {
        let mut hits = Hits::default();
        self.private_keys.find(text, &mut hits);
        self.formats.find(text, &mut hits);
        hits.into_sorted()
    }
}
