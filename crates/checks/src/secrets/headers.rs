//! Finds the headers of web requests that prove who someone is.

use regex::bytes::{Captures, Regex};

use super::hit::{Hit, Hits, What};
use super::value::{is_placeholder, is_program_code, is_random, is_type_name, is_word};
use super::{GAP, slice};
use crate::report::{SecretKind, Severity};

/// The fewest letters of a cookie that can tell visitors apart.
const LONG_COOKIE: usize = 16;

/// The fewest letters of a cookie that can prove who is signed in.
const SHORTEST_SESSION: usize = 8;

/// Parts of the names of cookies that say who is signed in.
const SESSION_NAMES: &[&str] = &[
    "sess", "sid", "auth", "token", "jwt", "login", "remember", "ticket",
];

/// The rules in a header that sets a cookie. Programs can write them in front of it.
const RULES: &[&str] = &["path", "domain", "expires", "max-age", "samesite"];

/// Finds headers in texts.
pub struct Headers {
    /// Finds `Authorization` with the method, if it is a known one, and what follows.
    authorization: Regex,
    /// Finds `Bearer` with a token where the name of the header is missing.
    bearer: Regex,
    /// Finds `Cookie` and `Set-Cookie` with the rest of the line.
    cookies: Regex,
}

impl Headers {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            authorization: Regex::new(&format!(
                r#"(?i-u)\bauthorization{GAP}[:=]{GAP}(?:(bearer|basic|digest|token|negotiate|ntlm|apikey|aws4-hmac-sha256)[ \t]+)?([^\s"'\\,;<>]{{6,}})([^\r\n"']*)"#
            ))?,
            bearer: Regex::new(r"(?i-u)\b(bearer)[ \t]+([\w.~+/=-]{16,})")?,
            cookies: Regex::new(&format!(
                r#"(?i-u)(["'\\]*)\b(set-)?cookie({GAP}[:=]{GAP})([^\r\n]*)"#
            ))?,
        })
    }

    /// Adds the secrets in the headers in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for found in self.cookies.captures_iter(text) {
            add_cookies(text, &found, hits);
        }
        for found in self.authorization.captures_iter(text) {
            add_authorization(text, &found, hits);
        }
        for found in self.bearer.captures_iter(text) {
            add_authorization(text, &found, hits);
        }
    }
}

/// Adds what follows the name of the header `Authorization`.
fn add_authorization(text: &[u8], found: &Captures<'_>, hits: &mut Hits) {
    let (Some(whole), Some(first)) = (found.get(0), found.get(2)) else {
        return;
    };
    let method = found.get(1).map(|method| slice(text, &method.range()));
    let value = slice(text, &first.range());
    // Without a known method it can be a sentence about the header
    let is_secret = if method.is_some() {
        !is_word(&value.to_lowercase()) || value.chars().skip(1).any(char::is_uppercase)
    } else {
        is_random(&value) && !is_type_name(&value) && !is_program_code(&value)
    };
    if !is_secret || is_placeholder(&value) {
        return;
    }
    // These two send a proof that was made with the secret, in several parts
    let is_proof = method.as_ref().is_some_and(|method| {
        method.eq_ignore_ascii_case("digest") || method.eq_ignore_ascii_case("aws4-hmac-sha256")
    });
    hits.add(Hit {
        start: whole.start(),
        value: if is_proof {
            first.start()..whole.end()
        } else {
            first.range()
        },
        kind: What::Secret(SecretKind::Authorization),
        name: method,
        severity: if is_proof {
            Severity::Medium
        } else {
            Severity::High
        },
    });
}

/// Adds the cookies of a header.
fn add_cookies(text: &[u8], found: &Captures<'_>, hits: &mut Hits) {
    let (Some(whole), Some(line)) = (found.get(0), found.get(4)) else {
        return;
    };
    let is_quoted = [1, 3]
        .iter()
        .filter_map(|group| found.get(*group))
        .any(|part| {
            part.as_bytes()
                .iter()
                .any(|letter| matches!(letter, b'"' | b'\''))
        });
    let length = line
        .as_bytes()
        .iter()
        .position(|letter| is_quoted && matches!(letter, b'"' | b'\'' | b'\\'))
        .unwrap_or(line.len());
    let mut start = line.start();
    for part in line.as_bytes()[..length].split(|letter| *letter == b';') {
        if let Some((name, value)) = cookie(text, start, part.len()) {
            let secret = slice(text, &value);
            if !is_placeholder(&secret) && !RULES.contains(&name.to_lowercase().as_str()) {
                hits.add(Hit {
                    start: whole.start(),
                    value,
                    kind: What::Secret(SecretKind::Cookie),
                    severity: cookie_severity(&name, &secret),
                    name: Some(name),
                });
            }
        }
        // What follows in a header that sets a cookie are its rules
        if found.get(2).is_some() {
            break;
        }
        start += part.len() + 1;
    }
}

/// Returns the name of a cookie and where its value is, or `None` when this part of a header has none.
fn cookie(text: &[u8], start: usize, length: usize) -> Option<(String, std::ops::Range<usize>)> {
    let part = &text[start..start + length];
    let leading = part
        .iter()
        .position(|letter| !letter.is_ascii_whitespace())?;
    let equals = part.iter().position(|letter| *letter == b'=')?;
    let name = part.get(leading..equals)?;
    let is_name = !name.is_empty()
        && name
            .iter()
            .all(|letter| letter.is_ascii_alphanumeric() || b"!#$%&'*+.^_`|~-".contains(letter));
    let value = &part[equals + 1..];
    let length = value
        .iter()
        .position(u8::is_ascii_whitespace)
        .unwrap_or(value.len());
    let start = start + equals + 1;
    (is_name && length > 0).then(|| {
        (
            String::from_utf8_lossy(name).into_owned(),
            start..start + length,
        )
    })
}

/// Returns how much a cookie matters. Many only hold a language or a choice.
fn cookie_severity(name: &str, value: &str) -> Severity {
    let name = name.to_lowercase();
    let is_session =
        SESSION_NAMES.iter().any(|part| name.contains(part)) || value.starts_with("eyJ");
    if is_session && value.len() >= SHORTEST_SESSION {
        Severity::High
    } else if value.len() >= LONG_COOKIE {
        Severity::Medium
    } else {
        Severity::Low
    }
}
