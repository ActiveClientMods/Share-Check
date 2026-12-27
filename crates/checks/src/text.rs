//! Makes texts from files ready for the window.

/// The most letters of a text that a report holds. Nobody reads more of it in the window.
pub const LONGEST_TEXT: usize = 1000;

/// The most letters of a text that only helps to find a place.
const LONGEST_EXCERPT: usize = 80;

/// Returns a text without signs that nobody sees, or `None` when there is nothing to read. A very long one
/// is cut and ends with three dots.
pub fn tidy(text: &str) -> Option<String> {
    cut(text, LONGEST_TEXT)
}

/// Returns the start of a text in one line, or `None` when there is nothing to read.
pub fn excerpt(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    cut(&words.join(" "), LONGEST_EXCERPT)
}

/// Does what [`tidy`] says with this many letters at most.
fn cut(text: &str, longest: usize) -> Option<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text: String = text
        .chars()
        .filter(|letter| *letter == '\n' || !letter.is_control())
        .collect();
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(match text.char_indices().nth(longest) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    })
}
