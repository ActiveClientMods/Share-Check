//! How the check of a file ended.

use std::mem;

use checks::{CheckError, FailureKind, Report, Secrets};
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

impl Outcome {
    /// Takes the secrets out of the report. A file that could not be checked has none.
    pub fn take_secrets(&mut self) -> Secrets {
        match self {
            Self::Report { report } => mem::take(&mut report.secrets),
            Self::Failure { .. } => Secrets::default(),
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
