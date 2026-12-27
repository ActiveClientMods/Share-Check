//! What could not be checked in a file.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Something in the file that no check looks at. The window lists it, so nobody relies on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Gap {
    /// Text that is part of an image, as on scanned pages.
    TextInImages,
    /// Layers that are switched off, when they can't be read or are shown by a rule of their own.
    HiddenLayers,
    /// Files inside the file of a kind that can't be checked, such as videos.
    EmbeddedFiles,
    /// The data behind pivot tables.
    PivotData,
    /// Connections to databases and other sources.
    DataConnections,
    /// Data behind the end of an image, such as the video of a moving photo.
    DataBehindImage,
    /// The small preview in a photo or an Office file. It can show what was removed later.
    Preview,
    /// What only the maker of a camera can read.
    MakerNotes,
    /// Data for newspapers and agencies.
    PressData,
    /// Email addresses, phone numbers and account numbers in a text, when nobody asked to search for them.
    ContactData,
    /// Names, addresses and other data about people in a text. Only people can tell them.
    PersonalData,
    /// Contents in recorded web requests that are written in Base64.
    EncodedContent,
    /// Text in a font that can't be read.
    UnreadableFonts,
    /// Properties of the document that are damaged.
    UnreadableProperties,
    /// More findings than a report holds. They matter less than those in it, or as much.
    FurtherFindings,
}
