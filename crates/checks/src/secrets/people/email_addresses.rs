//! Finds email addresses.

use regex::bytes::Regex;

use crate::report::PersonalDataKind;
use crate::secrets::hit::{Hit, Hits};

/// Names of accounts that belong to a program.
const PROGRAMS: [&str; 9] = [
    "git",
    "root",
    "nobody",
    "www-data",
    "noreply",
    "no-reply",
    "donotreply",
    "postmaster",
    "mailer-daemon",
];

/// Domains that only stand for a real one.
const PLACEHOLDERS: [&str; 4] = ["example.com", "example.org", "example.net", "domain.com"];

/// Ends of file names. Some have an @ in them, such as `logo@2x.png`.
const FILES: [&str; 16] = [
    "png", "jpg", "jpeg", "gif", "svg", "webp", "ico", "js", "mjs", "cjs", "css", "ts", "json",
    "html", "xml", "map",
];

/// From how many letters and digits on a name is one that a program made by chance, as in the number of
/// a message.
const RANDOM: (usize, usize) = (20, 6);

/// Finds email addresses.
pub struct EmailAddresses(Regex);

impl EmailAddresses {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when the pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        // Addresses of websites write the @ as %40
        Regex::new(concat!(
            r"([\p{Latin}0-9._+-]{1,64})(?:@|%40)",
            r"(?-u)((?:[A-Za-z0-9-]{1,63}\.)+[A-Za-z]{2,24})\b"
        ))
        .map(Self)
    }

    /// Adds the email addresses in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for found in self.0.captures_iter(text) {
            let (Some(whole), Some(name), Some(domain)) =
                (found.get(0), found.get(1), found.get(2))
            else {
                continue;
            };
            let is_address = is_person(name.as_bytes())
                && is_mail_domain(domain.as_bytes())
                && !is_login(&text[..whole.start()], &text[whole.end()..]);
            if is_address {
                hits.add(Hit::of_person(
                    PersonalDataKind::EmailAddress,
                    whole.range(),
                ));
            }
        }
    }
}

/// Returns whether the name in front of the @ can be that of a person.
fn is_person(name: &[u8]) -> bool {
    let name = String::from_utf8_lossy(name).to_lowercase();
    let digits = name.bytes().filter(u8::is_ascii_digit).count();
    let is_random = name.len() >= RANDOM.0 && digits >= RANDOM.1;
    let has_letter = name.bytes().any(|byte| byte.is_ascii_alphanumeric());
    has_letter && !is_random && !PROGRAMS.contains(&name.as_str())
}

/// Returns whether mail can go to a domain. It is none in `react@18.2.0-next.canary`.
fn is_mail_domain(domain: &[u8]) -> bool {
    let domain = String::from_utf8_lossy(domain).to_lowercase();
    let parts: Vec<&str> = domain.split('.').collect();
    let is_version = parts.len() > 2
        && parts.first().is_some_and(|part| {
            part.trim_start_matches('v')
                .bytes()
                .all(|byte| byte.is_ascii_digit())
        });
    let is_file = parts.last().is_some_and(|end| FILES.contains(end));
    !is_version && !is_file && !PLACEHOLDERS.contains(&domain.as_str())
}

/// Returns whether this is a login to a server instead, as in `ssh://deploy@server.example` and
/// `deploy@server.example:/var/www`.
fn is_login(before: &[u8], after: &[u8]) -> bool {
    let word = before
        .iter()
        .rposition(|byte| byte.is_ascii_whitespace() || b"\"'<>(,;".contains(byte))
        .map_or(before, |end| &before[end + 1..]);
    let host = word.windows(3).rposition(|bytes| bytes == b"://");
    let is_in_host =
        host.is_some_and(|start| word[start + 3..].iter().all(|byte| !b"/?#".contains(byte)));
    let has_path = after.first() == Some(&b':')
        && after
            .get(1)
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || b"/~".contains(byte));
    is_in_host || has_path
}
