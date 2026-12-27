//! Checks of photos and other images.

mod container;
mod coordinates;
mod exif;
mod heif;
mod location;
mod open_photo;

pub use container::{JPEG_START, PNG_START, unpack};
pub use heif::is_heif;
pub use location::Location;
pub use open_photo::Photo;
