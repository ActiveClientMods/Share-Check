//! Where in a file something was found.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where in a file something was found.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum Place {
    /// On a page.
    Page {
        /// The number of the page, starting at 1.
        page: u32,
        /// Where on the page.
        area: PageArea,
        /// How large the page is.
        page_size: PageSize,
    },
    /// It belongs to the document as a whole.
    Document,
}

/// A rectangle on a page as viewers show it, in millimetres from its upper left corner.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PageArea {
    /// The distance of its left edge.
    pub left: f64,
    /// The distance of its upper edge.
    pub top: f64,
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

/// The size of a page as viewers show it, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PageSize {
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}
