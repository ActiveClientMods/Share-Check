//! What the window learns when the check of a file ended.

use serde::Serialize;
use ts_rs::TS;
use worker::Outcome;

/// Tells the window how the check of a file ended.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FileChecked {
    /// The number of the file, see `AddedFile`.
    pub number: u32,
    /// How it ended.
    pub outcome: Outcome,
}
