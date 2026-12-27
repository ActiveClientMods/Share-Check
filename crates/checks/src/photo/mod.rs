//! Checks of photos and other images.

mod container;
mod coordinates;
mod exif;
mod location;
mod open_photo;

pub use container::{JPEG_START, PNG_START, unpack};
pub use location::Location;
pub use open_photo::Photo;
