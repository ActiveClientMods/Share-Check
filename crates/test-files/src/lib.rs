//! Builds the files that the tests check. All names, numbers and addresses in them are invented.

pub mod excel;
pub mod heif;
pub mod image;
mod office;
pub mod pdf;
pub mod powerpoint;
pub mod text;
pub mod word;

/// Tests use it to name what cameras write.
pub use exif;
/// Tests use it to paint what [`pdf::Page`] has no function for.
pub use pdf_writer;
