//! Where in a file something was found.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where in a file something was found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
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
    /// In a paragraph. Word only works out the pages when it shows a document, so they are not known.
    Paragraph {
        /// The part of the document it is in.
        part: TextPart,
        /// Its number in this part, starting at 1.
        number: u32,
        /// The heading above it, if there is one.
        heading: Option<String>,
        /// How the paragraph starts for those who read it. It has none when they see nothing.
        excerpt: Option<String>,
    },
    /// On a sheet of a workbook.
    Sheet {
        /// The name of the sheet.
        name: String,
        /// The cells as Excel writes them, such as `B4`, `C:D` for columns or `5:9` for rows. It has none
        /// when it is about the whole sheet.
        cells: Option<String>,
    },
    /// It belongs to the document as a whole.
    Document,
}

/// A part of a document with its own text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextPart {
    /// The main text.
    Body,
    /// What is at the top of pages.
    Header,
    /// What is at the bottom of pages.
    Footer,
    /// The notes at the bottom of pages.
    Footnotes,
    /// The notes at the end.
    Endnotes,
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
