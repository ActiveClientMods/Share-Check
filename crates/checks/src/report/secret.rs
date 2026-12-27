//! Secrets, which a report only holds masked.

use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What stands for the hidden part. It is always as long, so it doesn't tell the length.
const HIDDEN: &str = "••••••••";

/// The fewest letters of a secret whose start is shown. The start of a shorter one tells too much.
const LONG: usize = 20;

/// How many letters are shown at the start of a long secret.
const SHOWN: usize = 4;

/// What a secret is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SecretKind {
    /// A key that proves who a server or a person is.
    PrivateKey,
    /// A password.
    Password,
    /// What a program sends with each request to prove who it is.
    Authorization,
    /// A token or key for a service.
    Token,
    /// What a website remembers in a browser, such as who is signed in.
    Cookie,
}

impl SecretKind {
    /// Returns what a report shows of a secret of this kind.
    pub(crate) fn mask(self, value: &str) -> String {
        let may_show_start = !matches!(self, Self::Password | Self::PrivateKey);
        if may_show_start && value.chars().count() >= LONG {
            let start: String = value.chars().take(SHOWN).collect();
            return start + HIDDEN;
        }
        HIDDEN.to_owned()
    }
}

/// The secrets of a file. A finding names one of them by its number.
///
/// A report leaves them out when it is sent anywhere, and they can't be printed by accident.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secrets(Vec<String>);

impl Secrets {
    /// Keeps a secret and returns its number.
    pub(crate) fn keep(&mut self, value: String) -> u32 {
        self.0.push(value);
        u32::try_from(self.0.len() - 1).unwrap_or(u32::MAX)
    }

    /// Returns the secret with this number.
    #[must_use]
    pub fn get(&self, number: u32) -> Option<&str> {
        let index = usize::try_from(number).ok()?;
        self.0.get(index).map(String::as_str)
    }
}

impl Debug for Secrets {
    /// Writes how many there are, and nothing else.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Secrets({})", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    //! Tests that a masked secret tells next to nothing.

    use super::*;

    /// Secrets of several kinds and lengths.
    mod given_a_secret {
        use super::*;

        #[test]
        fn when_it_is_a_password_or_short_then_nothing_of_it_is_shown() {
            for (kind, value) in [
                (SecretKind::Password, "an-invented-and-very-long-password"),
                (SecretKind::PrivateKey, "-----BEGIN PRIVATE KEY-----"),
                (SecretKind::Token, "short-token"),
            ] {
                assert_eq!(kind.mask(value), HIDDEN);
            }
        }

        #[test]
        fn when_it_is_a_long_token_then_only_its_start_is_shown() {
            let masked = SecretKind::Token.mask("abcdefghijklmnopqrstuvwxyz");

            assert_eq!(masked, format!("abcd{HIDDEN}"));
        }

        #[test]
        fn when_secrets_are_printed_then_only_their_number_is_there() {
            let mut secrets = Secrets::default();
            secrets.keep("invented".to_owned());

            assert_eq!(format!("{secrets:?}"), "Secrets(1)");
            assert_eq!(secrets.get(0), Some("invented"));
            assert_eq!(secrets.get(1), None);
        }
    }
}
