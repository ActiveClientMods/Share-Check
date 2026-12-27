//! One thing a file would reveal.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Place;

/// How much a finding matters. Findings are shown in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Severity {
    /// Someone meant to hide this, and it is still there.
    High,
    /// It may be there by accident.
    Medium,
    /// Most files have it, and it rarely matters.
    Low,
}

/// What lies on top of covered text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Cover {
    /// A dark bar or another dark shape. It can also be an image that is dark there, or a dark
    /// background below text of the same colour.
    DarkShape,
    /// A shape of a lighter colour, such as a white box.
    LightShape,
    /// An image.
    Image,
    /// Nothing. The text has the same light colour as its background.
    SameColor,
    /// A mark for removal that was never applied. The text may still be visible.
    RedactionMark,
}

impl Cover {
    /// Returns how much text under this matters.
    #[must_use]
    pub fn severity(self) -> Severity {
        match self {
            Self::DarkShape | Self::RedactionMark => Severity::High,
            Self::LightShape | Self::Image | Self::SameColor => Severity::Medium,
        }
    }
}

/// What a property of a document tells. They are shown in this order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PropertyName {
    /// Who wrote it.
    Author,
    /// For which company.
    Company,
    /// Who is in charge of the author.
    Manager,
    /// Its title, which can differ from the name of the file.
    Title,
    /// What it is about.
    Subject,
    /// Words to find it by.
    Keywords,
    /// A program that made it.
    Program,
    /// When it was made.
    Created,
    /// When it was changed for the last time.
    Changed,
    /// Something else, with the name that the file gives it.
    Custom(String),
}

impl PropertyName {
    /// Returns how much a property with this name matters. People and companies matter more than what
    /// almost every file has.
    #[must_use]
    pub fn severity(&self) -> Severity {
        match self {
            Self::Author | Self::Company | Self::Manager => Severity::Medium,
            _ => Severity::Low,
        }
    }
}

/// One thing a file would reveal, with its exact place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum Finding {
    /// Text that is still in the file although something covers it.
    CoveredText {
        /// The covered text, one line at most.
        text: String,
        /// What lies on top of it.
        cover: Cover,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// A comment, which viewers may not show.
    Comment {
        /// What it says. A very long one is cut.
        text: String,
        /// Who wrote it, if the file says so.
        author: Option<String>,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// A file inside the file.
    AttachedFile {
        /// Its name, if it has one.
        name: Option<String>,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// A property of the document, such as its author.
    Property {
        /// What it tells.
        name: PropertyName,
        /// Its value. A very long one is cut.
        value: String,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
}

impl Finding {
    /// Returns how much it matters.
    #[must_use]
    pub fn severity(&self) -> Severity {
        match self {
            Self::CoveredText { severity, .. }
            | Self::Comment { severity, .. }
            | Self::AttachedFile { severity, .. }
            | Self::Property { severity, .. } => *severity,
        }
    }
}
