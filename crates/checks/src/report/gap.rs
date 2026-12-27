//! What could not be checked in a file.

use serde::Serialize;
use ts_rs::TS;

/// Something in the file that no check looks at. The window lists it, so nobody relies on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Gap {
    /// Text that is part of an image, as on scanned pages.
    TextInImages,
    /// Layers that are switched off.
    HiddenLayers,
    /// Text in a font that can't be read.
    UnreadableFonts,
}
