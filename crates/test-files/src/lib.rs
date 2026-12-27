//! Builds the files that the tests check. All names, numbers and addresses in them are invented.

pub mod excel;
mod office;
pub mod pdf;
pub mod word;

/// Tests use it to paint what [`pdf::Page`] has no function for.
pub use pdf_writer;
