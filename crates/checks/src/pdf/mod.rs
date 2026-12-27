//! Checks of PDF documents, and pictures of their pages.

mod covered_text;
mod document;
mod picture;

pub use covered_text::CoveredText;
pub use document::PdfDocument;
pub use picture::draw_page;
