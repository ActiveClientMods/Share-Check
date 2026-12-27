//! One thing a file would reveal.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Place, SecretKind};

/// How much a finding matters. Findings are shown in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Severity {
    /// Someone meant to hide this and it is still there, or it tells where someone was.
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

/// What a tracked change did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ChangeKind {
    /// Text was deleted. It is still in the file.
    Deleted,
    /// Text was added.
    Inserted,
    /// Text came here from another place.
    Moved,
}

impl ChangeKind {
    /// Returns how much a change of this kind matters.
    #[must_use]
    pub fn severity(self) -> Severity {
        match self {
            Self::Deleted => Severity::High,
            Self::Inserted | Self::Moved => Severity::Medium,
        }
    }
}

/// Whether something is about rows or columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Direction {
    /// Rows.
    Rows,
    /// Columns.
    Columns,
}

/// Why people don't see an object on a slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Concealment {
    /// Someone switched it off.
    Hidden,
    /// It lies outside of the slide.
    BesideSlide,
}

/// What a property of a document tells. They are shown in this order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PropertyName {
    /// Who wrote it.
    Author,
    /// Who changed it last.
    LastEditor,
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
    /// What someone wrote about it.
    Description,
    /// What it belongs to.
    Category,
    /// The folder it was saved in, which often has the name of a user in it.
    Folder,
    /// The number of a camera or lens. It connects all photos taken with it.
    SerialNumber,
    /// Whose camera it is.
    CameraOwner,
    /// The name of the computer it was edited on.
    Computer,
    /// The name of the place where a photo was taken.
    PlaceName,
    /// The camera or phone.
    Camera,
    /// The lens of the camera.
    Lens,
    /// When a photo was taken.
    Taken,
    /// Who has the rights.
    Copyright,
    /// A program that made it.
    Program,
    /// The template it was made from.
    Template,
    /// How many minutes someone worked on it.
    EditingMinutes,
    /// When it was made.
    Created,
    /// When it was changed for the last time.
    Changed,
    /// When it was printed for the last time.
    Printed,
    /// Something else, with the name that the file gives it.
    Custom(String),
}

impl PropertyName {
    /// Returns how much a property with this name matters. People and companies matter more than what
    /// almost every file has.
    #[must_use]
    pub fn severity(&self) -> Severity {
        match self {
            Self::Author
            | Self::LastEditor
            | Self::Company
            | Self::Manager
            | Self::Folder
            | Self::SerialNumber
            | Self::CameraOwner
            | Self::Computer
            | Self::PlaceName => Severity::Medium,
            _ => Severity::Low,
        }
    }
}

/// What data about a person is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PersonalDataKind {
    /// An email address.
    EmailAddress,
    /// A phone number.
    PhoneNumber,
    /// The number of a bank account.
    AccountNumber,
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
    /// Text that Word keeps because it tracks changes.
    TrackedChange {
        /// The text. A very long one is cut.
        text: String,
        /// What was done with it.
        change: ChangeKind,
        /// Who did it, if the file says so.
        author: Option<String>,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// Text that is marked as hidden.
    HiddenText {
        /// The text. A very long one is cut.
        text: String,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// What is on layers of a page that are switched off.
    HiddenLayer {
        /// The names of the hidden layers that the page uses. Some have none.
        names: Vec<String>,
        /// The start of the text. Layers with only images have none.
        text: Option<String>,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// A sheet that is hidden.
    HiddenSheet {
        /// What is in its first cells. An empty sheet has none.
        text: Option<String>,
        /// Whether it isn't even in the list of hidden sheets that Excel shows.
        is_very_hidden: bool,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// Neighbouring rows or columns that are hidden.
    HiddenCells {
        /// What is in the first cells.
        text: String,
        /// Whether they are rows or columns.
        direction: Direction,
        /// How much it matters.
        severity: Severity,
        /// Where they are.
        place: Place,
    },
    /// A slide that is left out of the show.
    HiddenSlide {
        /// The start of its text. A slide with only images has none.
        text: Option<String>,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// What a speaker wrote below a slide.
    SpeakerNotes {
        /// The text. A very long one is cut.
        text: String,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// An object on a slide that people don't see.
    HiddenObject {
        /// Its text, or what someone wrote to describe it.
        text: Option<String>,
        /// Why people don't see it.
        reason: Concealment,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// Where a photo was taken.
    Location {
        /// How far north, in degrees. It is negative in the south.
        latitude: f64,
        /// How far east, in degrees. It is negative in the west.
        longitude: f64,
        /// How much it matters.
        severity: Severity,
        /// Where it is.
        place: Place,
    },
    /// A link to another file.
    ExternalLink {
        /// The place of the other file.
        target: String,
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
    /// A password, a token or another secret. It is one finding however often it is in the file.
    Secret {
        /// What it is for.
        secret: SecretKind,
        /// How the file calls it, or whose it is.
        name: Option<String>,
        /// What is shown until the user wants to see the secret.
        masked: String,
        /// Its number among the secrets of the file.
        number: u32,
        /// How much it matters.
        severity: Severity,
        /// Where it is first.
        place: Place,
        /// Where else it is. Very many places are cut.
        further_places: Vec<Place>,
        /// How often it is there, also at places that were cut.
        count: u32,
    },
    /// Data about a person. It is one finding however often it is in the file.
    PersonalData {
        /// What it is.
        data: PersonalDataKind,
        /// The data itself.
        text: String,
        /// How much it matters.
        severity: Severity,
        /// Where it is first.
        place: Place,
        /// Where else it is. Very many places are cut.
        further_places: Vec<Place>,
        /// How often it is there, also at places that were cut.
        count: u32,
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
    /// Returns this finding of a file as one of the file around it. The `file` is the name of the inner one
    /// and `holder` its place.
    #[must_use]
    pub(crate) fn inside(mut self, file: Option<String>, holder: Place) -> Self {
        let place = self.place_mut();
        *place = Place::Inside {
            file,
            holder: Box::new(holder),
            place: Box::new(place.clone()),
        };
        self
    }

    /// Returns its place.
    fn place_mut(&mut self) -> &mut Place {
        match self {
            Self::CoveredText { place, .. }
            | Self::TrackedChange { place, .. }
            | Self::HiddenText { place, .. }
            | Self::HiddenLayer { place, .. }
            | Self::HiddenSheet { place, .. }
            | Self::HiddenCells { place, .. }
            | Self::HiddenSlide { place, .. }
            | Self::SpeakerNotes { place, .. }
            | Self::HiddenObject { place, .. }
            | Self::Location { place, .. }
            | Self::ExternalLink { place, .. }
            | Self::Comment { place, .. }
            | Self::AttachedFile { place, .. }
            | Self::Secret { place, .. }
            | Self::PersonalData { place, .. }
            | Self::Property { place, .. } => place,
        }
    }

    /// Returns how much it matters.
    #[must_use]
    pub fn severity(&self) -> Severity {
        match self {
            Self::CoveredText { severity, .. }
            | Self::TrackedChange { severity, .. }
            | Self::HiddenText { severity, .. }
            | Self::HiddenLayer { severity, .. }
            | Self::HiddenSheet { severity, .. }
            | Self::HiddenCells { severity, .. }
            | Self::HiddenSlide { severity, .. }
            | Self::SpeakerNotes { severity, .. }
            | Self::HiddenObject { severity, .. }
            | Self::Location { severity, .. }
            | Self::ExternalLink { severity, .. }
            | Self::Comment { severity, .. }
            | Self::AttachedFile { severity, .. }
            | Self::Secret { severity, .. }
            | Self::PersonalData { severity, .. }
            | Self::Property { severity, .. } => *severity,
        }
    }
}
