//! Checks of PDF documents, and pictures of their pages.

mod attached_files;
mod comments;
mod covered_text;
mod document;
mod files_inside;
mod hidden_layers;
mod on_page;
mod picture;
mod properties;
mod text;

pub use attached_files::AttachedFiles;
pub use comments::Comments;
pub use covered_text::CoveredText;
pub use document::PdfDocument;
pub use files_inside::visit_files_inside;
pub use hidden_layers::HiddenLayers;
pub use picture::draw_page;
pub use properties::Properties;
