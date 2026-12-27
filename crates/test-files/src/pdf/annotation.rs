//! Annotations, which lie on top of a page.

use super::Box;

/// An annotation of a page.
#[derive(Clone, Copy, Debug)]
pub enum Annotation {
    /// A filled square, as drawing tools of PDF readers add it. Its shade goes from 0 for black to 1 for white.
    Square(Box, f32),
    /// A mark for text that should be removed. The text is still there until the mark is applied.
    Redact(Box),
    /// A mark for two parts of the text inside a larger rectangle, which comes first.
    RedactParts(Box, [Box; 2]),
}

impl Annotation {
    /// Returns where it lies on the page.
    pub(super) fn area(self) -> Box {
        match self {
            Self::Square(area, _) | Self::Redact(area) | Self::RedactParts(area, _) => area,
        }
    }
}
