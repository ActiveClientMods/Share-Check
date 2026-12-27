//! Builds the files that the tests check. All names, numbers and addresses in them are invented.

pub mod pdf;

/// Tests use it to paint what [`pdf::Page`] has no function for.
pub use pdf_writer;
