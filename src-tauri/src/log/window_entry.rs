//! Entries that the window writes to the log.

use serde::Deserialize;
use tracing::{debug, error, info, trace, warn};
use ts_rs::TS;

/// The name that these entries have in the log.
pub const TARGET: &str = "window";

/// The most characters of a text. One entry can't fill the log.
const LONGEST_TEXT: usize = 2000;

/// How much an entry of the window matters.
#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WindowLevel {
    /// Every small step.
    Trace,
    /// For the search of a mistake.
    Debug,
    /// What usually happens.
    Info,
    /// Something is wrong, but the app goes on.
    Warning,
    /// Something failed.
    Error,
    /// The window can't go on.
    Fatal,
}

/// One entry that the window writes to the log.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WindowEntry {
    /// How much it matters.
    level: WindowLevel,
    /// The part of the window that wrote it.
    category: String,
    /// What happened.
    message: String,
}

/// Writes an entry of the window to the log.
#[tauri::command]
pub fn write_log(entry: WindowEntry) {
    let category = one_line(&entry.category);
    let message = one_line(&entry.message);
    match entry.level {
        WindowLevel::Trace => trace!(target: TARGET, category, "{message}"),
        WindowLevel::Debug => debug!(target: TARGET, category, "{message}"),
        WindowLevel::Info => info!(target: TARGET, category, "{message}"),
        WindowLevel::Warning => warn!(target: TARGET, category, "{message}"),
        WindowLevel::Error | WindowLevel::Fatal => error!(target: TARGET, category, "{message}"),
    }
}

/// Returns `text` on one line and not too long, so an entry can't look like several.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|letter| if letter.is_control() { ' ' } else { letter })
        .take(LONGEST_TEXT)
        .collect()
}

#[cfg(test)]
mod tests {
    //! Tests how texts of the window are written.

    use super::*;

    /// A text that would look like two entries.
    mod given_a_text_with_two_lines {
        use super::*;

        #[test]
        fn when_it_is_written_then_it_is_one_line() {
            assert_eq!(one_line("a\r\nb"), "a  b");
        }
    }

    /// A text that would fill the log.
    mod given_a_long_text {
        use super::*;

        #[test]
        fn when_it_is_written_then_it_is_cut() {
            assert_eq!(
                one_line(&"ä".repeat(LONGEST_TEXT + 1)),
                "ä".repeat(LONGEST_TEXT)
            );
        }
    }
}
