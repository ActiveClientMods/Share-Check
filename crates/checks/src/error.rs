//! Why a file could not be checked.

use std::error::Error as StdError;
use std::io;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

/// The codes of Windows for a file, or a part of it, that another program locks.
const LOCKED: [i32; 2] = [32, 33];

/// What a library says about a mistake.
type Cause = Box<dyn StdError + Send + Sync>;

/// Why a file could not be checked, with the cause.
#[derive(Debug, Error)]
pub enum CheckError {
    /// Windows could not read the file.
    #[error("the file can't be read")]
    Read(#[from] io::Error),
    /// It is a folder.
    #[error("folders can't be checked")]
    Folder,
    /// The file is larger than what is read.
    #[error("the file is too large")]
    TooLarge,
    /// The content is of no kind that can be checked.
    #[error("files of this kind can't be checked")]
    Unsupported,
    /// The file unpacks to more than what is read.
    #[error("the file unpacks to too much")]
    UnpacksTooLarge,
    /// The file needs a password.
    #[error("the file is encrypted")]
    Encrypted(#[source] Option<Cause>),
    /// The content breaks the rules of its format so badly that nothing can be read.
    #[error("the file is damaged")]
    Damaged(#[source] Cause),
    /// A page was asked for that the document doesn't have, or not any more.
    #[error("the document has no such page")]
    NoSuchPage,
    /// A pattern to search for is wrong.
    #[error("a pattern is wrong")]
    Pattern(#[source] Cause),
    /// The picture of a page could not be written.
    #[error("the picture can't be written")]
    Picture(#[source] Cause),
}

/// Why a file could not be checked, as the window learns it. The window has a sentence for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FailureKind {
    /// There is no file at this place or no such page in it, or not any more.
    NotFound,
    /// The user may not read the file.
    NoAccess,
    /// Another program locks the file.
    InUse,
    /// Windows could not read the file for another reason.
    Unreadable,
    /// It is a folder.
    Folder,
    /// The file is larger than what is read.
    TooLarge,
    /// The file unpacks to more than what is read, as a zip bomb does.
    UnpacksTooLarge,
    /// The content is of no kind that can be checked.
    Unsupported,
    /// The file needs a password.
    Encrypted,
    /// Nothing in the file can be read.
    Damaged,
    /// The check took too long.
    TimedOut,
    /// The check ended in the middle, for example because it needed too much memory.
    Stopped,
    /// The app made a mistake.
    Internal,
}

impl CheckError {
    /// Returns the kind of this error for the window.
    #[must_use]
    pub fn kind(&self) -> FailureKind {
        match self {
            Self::Read(cause) => read_failure(cause),
            Self::NoSuchPage => FailureKind::NotFound,
            Self::Pattern(_) | Self::Picture(_) => FailureKind::Internal,
            Self::Folder => FailureKind::Folder,
            Self::TooLarge => FailureKind::TooLarge,
            Self::UnpacksTooLarge => FailureKind::UnpacksTooLarge,
            Self::Unsupported => FailureKind::Unsupported,
            Self::Encrypted(_) => FailureKind::Encrypted,
            Self::Damaged(_) => FailureKind::Damaged,
        }
    }
}

/// Returns why Windows could not read a file.
fn read_failure(cause: &io::Error) -> FailureKind {
    if cause
        .raw_os_error()
        .is_some_and(|code| LOCKED.contains(&code))
    {
        return FailureKind::InUse;
    }
    match cause.kind() {
        io::ErrorKind::NotFound => FailureKind::NotFound,
        io::ErrorKind::PermissionDenied => FailureKind::NoAccess,
        _ => FailureKind::Unreadable,
    }
}
