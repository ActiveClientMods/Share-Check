//! Looks for secrets in web requests that a browser recorded, in the format HAR.

mod address;
mod entries;
mod recording;

use std::io::Read;

use self::address::shown_address;
use self::entries::for_each_entry;
use self::recording::{Body, Entry, Field};
use super::found_in_text::FoundInText;
use super::scanner::Scanner;
use crate::Options;
use crate::error::CheckError;
use crate::report::{Gap, Place, RequestPart};

/// The members that can come first in a recording. Logs in JSON can start in a similar way.
const FIRST_MEMBERS: &[&str] = &[
    "version", "creator", "browser", "pages", "entries", "comment",
];

/// Parts of the types of contents that no secrets are searched in when they are in Base64.
const MEDIA: &[&str] = &["image/", "font", "audio/", "video/"];

/// Parts of the types of pages and programs. They name passwords everywhere without holding one.
const PROGRAMS: &[&str] = &["html", "javascript", "ecmascript", "css", "svg"];

/// Returns whether a text that starts like this has recorded web requests.
pub fn is_recording(start: &[u8]) -> bool {
    let start: Vec<u8> = start
        .iter()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    start.strip_prefix(br#"{"log":{""#).is_some_and(|rest| {
        FIRST_MEMBERS
            .iter()
            .any(|member| rest.starts_with(member.as_bytes()))
    })
}

/// Returns the secrets in recorded web requests, and the data about people if it is searched for.
///
/// # Errors
///
/// Fails when the text can't be read or is no valid recording.
pub fn read_recording(text: impl Read, options: Options) -> Result<FoundInText, CheckError> {
    let scanner = Scanner::new(options)?;
    let mut found = FoundInText::default();
    let mut number = 0;
    for_each_entry(text, |entry| {
        number += 1;
        EntryScan::new(&scanner, &mut found, number, &entry).run(entry);
    })?;
    Ok(found)
}

/// Looks for secrets in one request and its answer.
struct EntryScan<'a> {
    /// Finds the secrets.
    scanner: &'a Scanner,
    /// Collects them.
    found: &'a mut FoundInText,
    /// The number of the request.
    number: u32,
    /// How the request was made.
    method: String,
    /// Where it went, without what can be secret.
    address: String,
}

impl<'a> EntryScan<'a> {
    /// Prepares the search in the request with this number.
    fn new(scanner: &'a Scanner, found: &'a mut FoundInText, number: u32, entry: &Entry) -> Self {
        let request = entry.request.as_ref();
        let method = request.and_then(|request| request.method.clone());
        let url = request.and_then(|request| request.url.as_deref());
        Self {
            scanner,
            found,
            number,
            method: method.unwrap_or_default(),
            address: shown_address(url.unwrap_or_default()),
        }
    }

    /// Looks through all parts.
    fn run(mut self, entry: Entry) {
        if let Some(request) = entry.request {
            self.scan(&request.url.unwrap_or_default(), RequestPart::Address);
            self.scan_headers(
                "Cookie",
                request.headers.unwrap_or_default(),
                request.cookies.unwrap_or_default(),
                RequestPart::RequestHeaders,
            );
            self.scan_body(request.body.unwrap_or_default(), RequestPart::RequestBody);
        }
        if let Some(response) = entry.response {
            self.scan_headers(
                "Set-Cookie",
                response.headers.unwrap_or_default(),
                response.cookies.unwrap_or_default(),
                RequestPart::ResponseHeaders,
            );
            self.scan_body(
                response.content.unwrap_or_default(),
                RequestPart::ResponseBody,
            );
        }
        for message in entry.messages.unwrap_or_default() {
            self.scan(&message.data.unwrap_or_default(), RequestPart::Messages);
        }
    }

    /// Looks through headers, or through the `cookies` when no header has them.
    fn scan_headers(
        &mut self,
        cookie_header: &str,
        headers: Vec<Field>,
        cookies: Vec<Field>,
        part: RequestPart,
    ) {
        let mut has_cookies = false;
        for header in headers {
            let name = header.name.unwrap_or_default();
            has_cookies |= name.eq_ignore_ascii_case(cookie_header);
            // The address is there once more
            if name.starts_with(':') {
                continue;
            }
            // Some browsers put several headers with the same name into one
            for value in header.value.unwrap_or_default().lines() {
                self.scan(&format!("{name}: {value}"), part);
            }
        }
        if !has_cookies {
            for cookie in cookies {
                let (name, value) = (
                    cookie.name.unwrap_or_default(),
                    cookie.value.unwrap_or_default(),
                );
                self.scan(&format!("{cookie_header}: {name}={value}"), part);
            }
        }
    }

    /// Looks through a content.
    fn scan_body(&mut self, body: Body, part: RequestPart) {
        let mime_type = body.mime_type.unwrap_or_default().to_lowercase();
        let is_one_of = |types: &[&str]| types.iter().any(|part| mime_type.contains(part));
        let text = body.text.unwrap_or_default();
        if body
            .encoding
            .is_some_and(|encoding| encoding.eq_ignore_ascii_case("base64"))
        {
            if !text.is_empty()
                && !is_one_of(MEDIA)
                && !self.found.gaps.contains(&Gap::EncodedContent)
            {
                self.found.gaps.push(Gap::EncodedContent);
            }
        } else if is_one_of(PROGRAMS) {
            self.add(&text, self.scanner.find_certain(text.as_bytes()), part);
        } else {
            self.scan(&text, part);
        }
        if text.is_empty() {
            for field in body.params.unwrap_or_default() {
                let (name, value) = (
                    field.name.unwrap_or_default(),
                    field.value.unwrap_or_default(),
                );
                self.scan(&format!("{name}={value}"), part);
            }
        }
    }

    /// Looks for secrets of all kinds in a part of the request.
    fn scan(&mut self, text: &str, part: RequestPart) {
        self.add(text, self.scanner.find_all(text.as_bytes()), part);
    }

    /// Adds what was found in a part of the request.
    fn add(&mut self, text: &str, hits: impl Iterator<Item = super::hit::Hit>, part: RequestPart) {
        for hit in hits {
            let place = Place::Request {
                number: self.number,
                method: self.method.clone(),
                address: self.address.clone(),
                part,
            };
            self.found.add(text.as_bytes(), hit, place);
        }
    }
}
