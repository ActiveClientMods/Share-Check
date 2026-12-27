//! How the outcome of a check gets from the worker to the app.

use checks::Secrets;
use serde::{Deserialize, Serialize};

use crate::outcome::Outcome;

/// An outcome together with its secrets, which a report itself never sends.
#[derive(Serialize, Deserialize)]
pub struct Answer {
    /// How the check ended.
    outcome: Outcome,
    /// The secrets that findings name by their number.
    secrets: Secrets,
}

impl From<Outcome> for Answer {
    fn from(mut outcome: Outcome) -> Self {
        Self {
            secrets: outcome.take_secrets(),
            outcome,
        }
    }
}

impl From<Answer> for Outcome {
    fn from(
        Answer {
            mut outcome,
            secrets,
        }: Answer,
    ) -> Self {
        if let Self::Report { report } = &mut outcome {
            report.secrets = secrets;
        }
        outcome
    }
}
