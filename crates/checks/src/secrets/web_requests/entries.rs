//! Reads the requests in a HAR file one by one, so the file can be of any size.

use std::fmt::{self, Formatter};
use std::io::Read;

use serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::error::Category;

use super::recording::Entry;
use crate::error::CheckError;

/// Calls `use_entry` with each request in `text`.
///
/// # Errors
///
/// Fails when the text can't be read or is no valid recording.
pub fn for_each_entry(text: impl Read, mut use_entry: impl FnMut(Entry)) -> Result<(), CheckError> {
    let mut json = serde_json::Deserializer::from_reader(text);
    let log = Member {
        name: "log",
        value: Member {
            name: "entries",
            value: Entries(&mut use_entry),
        },
    };
    log.deserialize(&mut json)
        .and_then(|()| json.end())
        .map_err(|cause| match cause.classify() {
            Category::Io => CheckError::Read(cause.into()),
            _ => CheckError::Damaged(cause.into()),
        })
}

/// Reads one member of an object with `value` and skips the others.
struct Member<S> {
    /// The name of the member.
    name: &'static str,
    /// What reads it.
    value: S,
}

impl<'de, S: DeserializeSeed<'de, Value = ()>> DeserializeSeed<'de> for Member<S> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<(), D::Error> {
        json.deserialize_map(self)
    }
}

impl<'de, S: DeserializeSeed<'de, Value = ()>> Visitor<'de> for Member<S> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "an object with `{}`", self.name)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<(), A::Error> {
        let mut value = Some(self.value);
        while let Some(name) = object.next_key::<String>()? {
            match value.take_if(|_| name == self.name) {
                Some(value) => object.next_value_seed(value)?,
                None => {
                    object.next_value::<IgnoredAny>()?;
                }
            }
        }
        // Without the member this would be another kind of file, or a damaged one
        value.map_or(Ok(()), |_| Err(A::Error::missing_field(self.name)))
    }
}

/// Reads the list of requests.
struct Entries<'a, F>(&'a mut F);

impl<'de, F: FnMut(Entry)> DeserializeSeed<'de> for Entries<'_, F> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<(), D::Error> {
        json.deserialize_seq(self)
    }
}

impl<'de, F: FnMut(Entry)> Visitor<'de> for Entries<'_, F> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a list of requests")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<(), A::Error> {
        while let Some(entry) = list.next_element()? {
            (self.0)(entry);
        }
        Ok(())
    }
}
