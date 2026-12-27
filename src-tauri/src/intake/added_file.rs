//! What the window learns about a file it got.

use serde::Serialize;
use ts_rs::TS;

/// A file that was handed to the app.
///
/// The window gets the name to show it, but not the path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AddedFile {
    /// Tells files apart, also when they have the same name.
    pub number: u32,
    /// The name of the file without its folder.
    pub name: String,
}
