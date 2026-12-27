//! Builds PDF files.

mod annotation;
mod bomb;
mod file;
mod page;
mod shared;

pub use annotation::Annotation;
pub use bomb::bomb;
pub use file::{Document, build};
pub use page::{Box, Page};
