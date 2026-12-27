//! Finds secrets that can be told by how they look, whatever stands around them.

use regex::bytes::Regex;

use super::hit::{Hit, Hits, What};
use super::value::is_placeholder;
use crate::report::{SecretKind, Severity};

/// How the tokens of a service look.
struct Format {
    /// The name of the service or of the format, if there is one.
    name: Option<&'static str>,
    /// How much such a token matters.
    severity: Severity,
    /// The pattern. It has one group, which is the token.
    pattern: &'static str,
}

/// Returns the format of tokens that give access to a service.
const fn access(name: &'static str, pattern: &'static str) -> Format {
    Format {
        name: Some(name),
        severity: Severity::High,
        pattern,
    }
}

/// The formats that are known.
const FORMATS: &[Format] = &[
    access("JWT", r"\b(eyJ[\w-]{8,}\.eyJ[\w-]{8,}(?:\.[\w-]*)?)"),
    access(
        "GitHub",
        r"\b(gh[pousr]_[A-Za-z0-9]{36,}|github_pat_\w{50,})",
    ),
    access("GitLab", r"\b(gl(?:pat|dt|rt|cbt|ptt|soat)-[\w-]{20,})"),
    access(
        "Slack",
        r"\b(xox[abeoprs]-[A-Za-z0-9-]{10,}|https://hooks\.slack\.com/services/[A-Za-z0-9/]{30,})",
    ),
    access(
        "Discord",
        r"\b(https://discord(?:app)?\.com/api/webhooks/\d+/[\w-]{50,})",
    ),
    access(
        "Google",
        r"\b(AIza[\w-]{35}|ya29\.[\w-]{20,}|GOCSPX-[\w-]{28})",
    ),
    access(
        "Stripe",
        r"\b([rs]k_(?:live|test)_[A-Za-z0-9]{16,}|whsec_[A-Za-z0-9]{24,})",
    ),
    access("npm", r"\b(npm_[A-Za-z0-9]{36})\b"),
    access("PyPI", r"\b(pypi-[\w-]{50,})"),
    access("SendGrid", r"\b(SG\.[\w-]{16,}\.[\w-]{16,})"),
    access("DigitalOcean", r"\b(do[opr]_v1_[0-9a-f]{64})\b"),
    // Alone it only says which key it is. The other half is the secret
    Format {
        name: Some("AWS"),
        severity: Severity::Medium,
        pattern: r"\b((?:AKIA|ASIA)[A-Z0-9]{16})\b",
    },
    // Whoever has such an address can open it
    Format {
        name: None,
        severity: Severity::High,
        pattern: r"[?&](?:sig|X-Amz-Signature|X-Goog-Signature)=([\w%+/-]{32,})",
    },
    // Several services use this start
    Format {
        name: None,
        severity: Severity::High,
        pattern: r"\b(sk-[\w-]{32,})",
    },
];

/// Finds secrets by how they look.
pub struct Formats(Regex);

impl Formats {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        let patterns: Vec<&str> = FORMATS.iter().map(|format| format.pattern).collect();
        Regex::new(&format!("(?-u){}", patterns.join("|"))).map(Self)
    }

    /// Adds the tokens in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for found in self.0.captures_iter(text) {
            // The group that matched belongs to the format at the same place in the list
            let token = FORMATS
                .iter()
                .zip(found.iter().skip(1))
                .find_map(|(format, group)| Some((format, group?)));
            let Some((format, token)) = token else {
                continue;
            };
            if !is_made_by_chance(token.as_bytes()) {
                continue;
            }
            hits.add(Hit {
                start: token.start(),
                value: token.range(),
                kind: What::Secret(SecretKind::Token),
                name: format.name.map(str::to_owned),
                severity: format.severity,
            });
        }
    }
}

/// Returns whether a token has digits, and isn't one from an instruction.
fn is_made_by_chance(token: &[u8]) -> bool {
    token.iter().any(u8::is_ascii_digit) && !is_placeholder(&String::from_utf8_lossy(token))
}
