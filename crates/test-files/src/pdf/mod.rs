//! Builds PDF files.

mod annotation;
mod file;
mod page;

pub use annotation::Annotation;
pub use file::build;
pub use page::{Box, Page};
