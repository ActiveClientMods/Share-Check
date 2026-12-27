//! How the check of a file ended.

use checks::{CheckError, FailureKind, Report};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How the check of a file ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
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
