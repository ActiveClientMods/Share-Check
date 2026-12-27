//! Finds tokens, passwords, cookies and other secrets in logs, other texts and recorded web requests.

mod formats;
mod found_secrets;
mod headers;
mod hit;
mod log_text;
mod named;
mod private_keys;
mod scanner;
mod text_reader;
mod value;
mod web_requests;

use std::io::{self, BufReader, Read};
use std::ops::Range;

use self::log_text::read_log;
use self::text_reader::TextReader;
use self::web_requests::{is_recording, read_recording};
use crate::detect::FileKind;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Findings, Gap};

pub use self::found_secrets::FoundSecrets;
pub use self::text_reader::Encoding;

/// The pattern for what can be between a name, its separator and its value: spaces, quotes and
/// brackets of lists.
const GAP: &str = r#"[ \t"'\\\[]*"#;

/// How much of a text has to be known to tell recorded web requests from other texts, in bytes.
const TEXT_START: u64 = 1024;

/// Returns the secrets in a text with this encoding, and the kind of the file.
///
/// # Errors
///
/// Fails when the text can't be read, or when it holds web requests and is damaged.
pub fn read_text(
    source: impl Read,
    encoding: Encoding,
) -> Result<(FoundSecrets, FileKind), CheckError> {
    let mut text = TextReader::new(source, encoding);
    let mut start = Vec::new();
    text.by_ref().take(TEXT_START).read_to_end(&mut start)?;
    let is_recording = is_recording(&start);
    let text = io::Cursor::new(start).chain(text);
    if is_recording {
        Ok((read_recording(BufReader::new(text))?, FileKind::WebRequests))
    } else {
        Ok((read_log(text)?, FileKind::Text))
    }
}

/// Reports the secrets that were found while the text was read.
pub struct Secrets;

impl Check<FoundSecrets> for Secrets {
    fn id(&self) -> CheckId {
        CheckId::Secrets
    }

    fn run(&self, document: &FoundSecrets, findings: &mut Findings) -> Result<(), CheckError> {
        document.report(findings);
        document.gaps.iter().for_each(|gap| findings.add_gap(*gap));
        findings.add_gap(Gap::PersonalData);
        Ok(())
    }
}

/// Returns a part of a text. Bytes that are no valid text are replaced.
fn slice(text: &[u8], range: &Range<usize>) -> String {
    String::from_utf8_lossy(&text[range.clone()]).into_owned()
}
