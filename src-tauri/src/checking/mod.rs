//! Checks files in the background and tells the window what was found.

pub mod chosen_options;
mod file_checked;

use std::path::PathBuf;

use tauri::async_runtime::{self, JoinHandle};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tracing::{error, info, warn};
use worker::{Outcome, Workers};

use self::chosen_options::ChosenOptions;
use self::file_checked::FileChecked;
use crate::intake::Intake;

/// The event that tells the window how the check of a file ended. Its payload is a `FileChecked`.
const FILE_CHECKED: &str = "file-checked";

/// A check in the background. It stops when this is dropped, together with its worker.
pub struct RunningCheck(JoinHandle<()>);

impl RunningCheck {
    /// Runs `check` in the background.
    pub fn spawn(check: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(async_runtime::spawn(check))
    }
}

impl Drop for RunningCheck {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Checks the file at `path` in the background. The window knows it by `number`.
pub fn start<R: Runtime>(app: AppHandle<R>, number: u32, path: PathBuf) -> RunningCheck {
    RunningCheck::spawn(async move {
        let options = app.state::<ChosenOptions>().get();
        let mut outcome = app.state::<Workers>().check(&path, options).await;
        app.state::<Intake>()
            .keep_secrets(number, outcome.take_secrets());
        log(number, &outcome);
        if let Err(cause) = app.emit(FILE_CHECKED, FileChecked { number, outcome }) {
            error!(number, %cause, "Could not tell the window about a checked file");
        }
    })
}

/// Logs how a check ended, without anything from the file.
fn log(number: u32, outcome: &Outcome) {
    match outcome {
        Outcome::Report { report } => info!(
            number,
            kind = ?report.file_kind,
            findings = report.findings.len(),
            "Checked a file"
        ),
        Outcome::Failure { failure } => warn!(number, ?failure, "Could not check a file"),
    }
}
