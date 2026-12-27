//! How the check of a file ended.

use checks::{CheckError, FailureKind, Report};
use serde::Serialize;
use ts_rs::TS;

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

/// How the check of a file ended.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
#[ts(export)]
pub enum Outcome {
    /// The checks ran.
    Report {
        /// What they found.
        report: Report,
    },
    /// The file could not be checked.
    Failure {
        /// Why not.
        failure: FailureKind,
    },
}

impl Outcome {
    /// Returns the outcome of a check that stopped by a mistake in the app.
    pub fn crashed() -> Self {
        Self::Failure {
            failure: FailureKind::Internal,
        }
    }
}

impl From<Result<Report, CheckError>> for Outcome {
    fn from(result: Result<Report, CheckError>) -> Self {
        match result {
            Ok(report) => Self::Report { report },
            Err(cause) => Self::Failure {
                failure: cause.kind(),
            },
        }
    }
}
