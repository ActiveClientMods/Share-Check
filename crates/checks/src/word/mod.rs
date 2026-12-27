//! Checks of Word documents.

mod comments;
mod document;
mod hidden_text;
mod paragraphs;
mod properties;
mod styles;
mod tracked_changes;

pub use comments::Comments;
pub use document::WordDocument;
pub use hidden_text::HiddenText;
pub use properties::Properties;
pub use tracked_changes::TrackedChanges;

/// Returns whether a namespace is the one of texts in Word. Both versions of the standard have their own.
fn is_word(namespace: &str) -> bool {
    [
        "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
        "http://purl.oclc.org/ooxml/wordprocessingml/main",
    ]
    .contains(&namespace)
}
