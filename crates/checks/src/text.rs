//! Makes texts from files ready for the window.

/// The most letters of a text that a report holds. Nobody reads more of it in the window.
pub const LONGEST_TEXT: usize = 1000;

/// The most letters of a text that only helps to find a place.
const LONGEST_EXCERPT: usize = 80;

/// The most letters of what is in hidden cells or on a hidden slide. It is enough to see what it is about.
const LONGEST_SAMPLE: usize = 300;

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

/// Returns the start of what is on a slide, or `None` when there is nothing to read.
pub fn sample(text: &str) -> Option<String> {
    cut(text, LONGEST_SAMPLE)
}

/// Collects the start of what is in many cells.
#[derive(Default)]
pub struct Sample {
    /// The values so far, with a line for each row.
    text: String,
    /// The number of the last row with a value.
    row: u32,
}

impl Sample {
    /// Adds the value of a cell in this row. Does nothing when there is enough already.
    pub fn add(&mut self, row: u32, value: &str) {
        if value.trim().is_empty() || self.text.len() > 4 * LONGEST_SAMPLE {
            return;
        }
        if !self.text.is_empty() {
            self.text
                .push_str(if row == self.row { " | " } else { "\n" });
        }
        self.row = row;
        self.text.extend(value.chars().take(LONGEST_SAMPLE));
    }

    /// Returns the values, or `None` when all cells were empty.
    pub fn text(&self) -> Option<String> {
        cut(&self.text, LONGEST_SAMPLE)
    }
}

/// Does what [`tidy`] says with this many letters at most.
pub fn cut(text: &str, longest: usize) -> Option<String> {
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
