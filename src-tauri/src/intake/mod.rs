//! How files get into the app.

mod added_file;
mod drops;

pub use added_file::FileNumbers;
pub use drops::on_window_event;
