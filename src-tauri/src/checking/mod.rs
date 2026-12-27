//! Checks files in the background and tells the window what was found.

mod file_checked;

use std::path::PathBuf;

use tauri::{AppHandle, Emitter, Manager, Runtime, async_runtime};
use tracing::{error, info, warn};
use worker::{Outcome, Workers};

use self::file_checked::FileChecked;

/// The event that tells the window how the check of a file ended. Its payload is a `FileChecked`.
const FILE_CHECKED: &str = "file-checked";

/// Checks the file at `path` in the background. The window knows it by `number`.
pub fn start<R: Runtime>(app: AppHandle<R>, number: u32, path: PathBuf) {
    async_runtime::spawn(async move {
        let outcome = app.state::<Workers>().check(&path).await;
        log(number, &outcome);
        if let Err(cause) = app.emit(FILE_CHECKED, FileChecked { number, outcome }) {
            error!(number, %cause, "Could not tell the window about a checked file");
        }
    });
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
