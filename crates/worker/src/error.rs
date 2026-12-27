//! What can go wrong with a worker.

use std::io;
use std::process::ExitStatus;
use std::time::Duration;

use checks::FailureKind;
use thiserror::Error;
use tokio::sync::AcquireError;

/// Why a worker gave no answer. The texts hold nothing from the file, so they can be logged.
#[derive(Debug, Error)]
pub enum WorkerError {
    /// The app stopped handing out workers.
    #[error("no workers are handed out any more")]
    Closed(#[from] AcquireError),
    /// Windows did not start the worker.
    #[error("the worker did not start: {0}")]
    Start(#[source] io::Error),
    /// Windows did not set the limits of the worker.
    #[error("the worker got no limits: {0}")]
    Limit(#[source] windows::core::Error),
    /// The worker could not be talked to.
    #[error("the worker broke off: {0}")]
    BrokeOff(#[source] io::Error),
    /// The worker ran longer than it may.
    #[error("the worker took longer than {0:?}")]
    TimedOut(Duration),
    /// The worker ended without finishing, as when it runs out of memory.
    #[error("the worker stopped with {0}")]
    Stopped(ExitStatus),
    /// The answer of the worker makes no sense. The cause may quote it, so it isn't in the text.
    #[error("the worker gave a wrong answer")]
    Answer(#[source] serde_json::Error),
}

impl WorkerError {
    /// Returns the kind of this error for the window.
    #[must_use]
    pub fn kind(&self) -> FailureKind {
        match self {
            Self::TimedOut(_) => FailureKind::TimedOut,
            Self::BrokeOff(_) | Self::Stopped(_) => FailureKind::Stopped,
            Self::Closed(_) | Self::Start(_) | Self::Limit(_) | Self::Answer(_) => {
                FailureKind::Internal
            }
        }
    }
}
