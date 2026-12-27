//! Why a file could not be checked.

use std::io;

use hayro_syntax::LoadPdfError;
use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

/// Why a file could not be checked, with the cause.
#[derive(Debug, Error)]
pub enum CheckError {
    /// Windows could not read the file.
    #[error("the file can't be read")]
    Read(#[from] io::Error),
    /// The content is of no kind that can be checked.
    #[error("files of this kind can't be checked")]
    Unsupported,
    /// The file needs a password.
    #[error("the file is encrypted")]
    Encrypted(#[source] LoadPdfError),
    /// The content breaks the rules of its format so badly that nothing can be read.
    #[error("the file is damaged")]
    Damaged(#[source] LoadPdfError),
}

/// Why a file could not be checked, as the window learns it. The window has a sentence for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FailureKind {
    /// Windows could not read the file.
    Unreadable,
    /// The content is of no kind that can be checked.
    Unsupported,
    /// The file needs a password.
    Encrypted,
    /// Nothing in the file can be read.
    Damaged,
    /// The app made a mistake.
    Internal,
}

impl CheckError {
    /// Returns the kind of this error for the window.
    #[must_use]
    pub fn kind(&self) -> FailureKind {
        match self {
            Self::Read(_) => FailureKind::Unreadable,
            Self::Unsupported => FailureKind::Unsupported,
            Self::Encrypted(_) => FailureKind::Encrypted,
            Self::Damaged(_) => FailureKind::Damaged,
        }
    }
}
