//! Finds secrets by the name in front of them, such as `password=`.

use std::ops::Range;

use regex::bytes::{Captures, Regex};

use super::hit::{Hit, Hits, What};
use super::value::{is_placeholder, is_program_code, is_random, is_type_name, is_uuid, is_word};
use super::{GAP, slice};
use crate::report::{SecretKind, Severity};

/// The most letters of a name.
const LONGEST_NAME: usize = 60;

/// The most bytes of a value in quotes.
const LONGEST_VALUE: usize = 4096;

/// The fewest letters of a token that is hardly anything else.
const LONG_TOKEN: usize = 20;

/// Parts of the names of tokens that aren't secret. They ask for the next page or count something.
const HARMLESS_NAMES: &[&str] = &[
    "page", "next", "continu", "cursor", "cancel", "sync", "max", "public",
];

/// Parts of the names of tokens that end soon or are only worth something together with others.
const WEAK_NAMES: &[&str] = &["csrf", "xsrf", "session", "sessid"];

/// Finds secrets by their names.
pub struct Names {
    /// Finds the end of a name, what separates it, and the start of the value.
    named: Regex,
    /// Finds the name and password of a user in an address.
    address: Regex,
}

/// A value with a name in front of it.
struct Named {
    /// The whole name.
    name: String,
    /// The value.
    value: String,
    /// Whether it follows a colon without quotes, and further words follow. It can be a sentence.
    is_in_sentence: bool,
    /// Whether it is what a program writes there, such as the type of a variable.
    is_code: bool,
}

impl Names {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            named: Regex::new(&format!(
                r#"(?i-u)(?:(passwor[dt]|passwd|passphrase|passcode|pwd|kennwort)|secret|token|credentials?|session[-_ ]?id|sessid|(?:api|access|account|private|signing|encryption|master)[-_ ]?key)\d{{0,2}}({GAP})(=>|[:=])({GAP})([^\s"'\\&,;<>]+)"#
            ))?,
            address: Regex::new(r#"(?-u)://([^\s/:@"'<>?#\\]{0,100}):([^\s/@"'<>?#\\]{1,200})@"#)?,
        })
    }

    /// Adds the secrets with a name in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for found in self.address.captures_iter(text) {
            add_password_of_address(text, &found, hits);
        }
        for found in self.named.captures_iter(text) {
            add_named(text, &found, hits);
        }
    }
}

/// Adds the password in an address such as `https://erika:password@example.com`.
fn add_password_of_address(text: &[u8], found: &Captures<'_>, hits: &mut Hits) {
    let (Some(user), Some(password)) = (found.get(1), found.get(2)) else {
        return;
    };
    let value = slice(text, &password.range());
    if is_placeholder(&value) || value.to_lowercase().contains("passw") {
        return;
    }
    let user = slice(text, &user.range());
    hits.add(Hit {
        start: password.start(),
        value: password.range(),
        kind: What::Secret(SecretKind::Password),
        name: (!user.is_empty()).then_some(user),
        severity: Severity::High,
    });
}

/// Adds a value that follows the name of a secret.
fn add_named(text: &[u8], found: &Captures<'_>, hits: &mut Hits) {
    let (Some(whole), Some(separator), Some(gap), Some(value)) =
        (found.get(0), found.get(3), found.get(4), found.get(5))
    else {
        return;
    };
    let start = name_start(text, whole.start());
    let name_end = found.get(2).map_or(whole.start(), |gap| gap.start());
    let quote = gap
        .as_bytes()
        .iter()
        .rfind(|letter| matches!(letter, b'"' | b'\''));
    let range = match quote {
        Some(quote) => until_quote(text, value.start(), *quote),
        None => value.range(),
    };
    let raw = slice(text, &range);
    let after = &text[range.end..];
    let is_described = quote.is_none() && separator.as_bytes() == b":";
    let named = Named {
        name: slice(text, &(start..name_end)),

        is_in_sentence: is_described && is_followed_by_word(after),
        is_code: quote.is_none() && is_program_code(&raw)
            || is_described && (is_type_name(&raw) || after.starts_with(b"<")),
        value: raw,
    };
    let is_password = found.get(1).is_some();
    let severity = if is_password {
        password_severity(&named)
    } else {
        token_severity(&named)
    };
    if let Some(severity) = severity {
        hits.add(Hit {
            start,
            value: range,
            kind: What::Secret(if is_password {
                SecretKind::Password
            } else {
                SecretKind::Token
            }),
            name: Some(named.name),
            severity,
        });
    }
}

/// Returns where the name starts whose end starts at `end`, as in `db.admin_password`.
fn name_start(text: &[u8], end: usize) -> usize {
    let length = text[..end]
        .iter()
        .rev()
        .take(LONGEST_NAME)
        .take_while(|letter| letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'-' | b'.'))
        .count();
    end - length
}

/// Returns the range from `start` to the closing quote, or to the end of the line when there is none.
fn until_quote(text: &[u8], start: usize, quote: u8) -> Range<usize> {
    let rest = &text[start..text.len().min(start + LONGEST_VALUE)];
    let length = rest
        .iter()
        .position(|letter| *letter == quote || matches!(letter, b'\r' | b'\n'))
        .unwrap_or(rest.len());
    // Inside other quotes the closing one has a backslash in front of it
    let escapes = rest[..length]
        .iter()
        .rev()
        .take_while(|letter| **letter == b'\\')
        .count();
    start..start + length - escapes
}

/// Returns whether a word or number follows in the same line.
fn is_followed_by_word(rest: &[u8]) -> bool {
    rest.iter()
        .position(|letter| !matches!(letter, b' ' | b'\t'))
        .is_some_and(|spaces| {
            spaces > 0 && (rest[spaces].is_ascii_alphanumeric() || rest[spaces] == b'(')
        })
}

/// Returns how much a value after the name of a password matters, or `None` when it is no password.
fn password_severity(named: &Named) -> Option<Severity> {
    let Named {
        name,
        value,
        is_in_sentence,
        is_code,
    } = named;
    let lower = value.to_lowercase();
    // Texts of forms and programs repeat the word
    let repeats_name = ["passw", "kennw", "pwd"]
        .iter()
        .any(|word| lower.contains(word));
    let bare = value.trim_matches(|letter: char| letter.is_ascii_punctuation());
    let is_part_of_sentence = is_word(bare) || bare.bytes().all(|letter| letter.is_ascii_digit());
    let is_sentence =
        value.split_whitespace().count() > 2 || (*is_in_sentence && is_part_of_sentence);
    // Unix calls the current folder PWD
    let is_folder = name.to_lowercase().ends_with("wd")
        && (value.starts_with(['/', '~', '\\']) || value.get(1..2) == Some(":"));
    if is_placeholder(value)
        || repeats_name
        || is_sentence
        || is_folder
        || value.starts_with('=')
        || *is_code
    {
        return None;
    }
    Some(if is_word(value) {
        Severity::Medium
    } else {
        Severity::High
    })
}

/// Returns how much a value after the name of a token matters, or `None` when it is no token.
fn token_severity(named: &Named) -> Option<Severity> {
    let name = named.name.to_lowercase();
    let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
    // Logs number everything, also what nobody can use
    let is_number = has(&["session"]) && is_uuid(&named.value);
    if has(HARMLESS_NAMES)
        || is_number
        || named.is_code
        || is_placeholder(&named.value)
        || !is_random(&named.value)
    {
        return None;
    }
    let is_unclear = has(WEAK_NAMES) || named.value.len() < LONG_TOKEN || is_uuid(&named.value);
    Some(if is_unclear {
        Severity::Medium
    } else {
        Severity::High
    })
}
