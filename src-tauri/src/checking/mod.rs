//! Checks files in the background and tells the window what was found.

mod outcome;

use std::path::PathBuf;

use tauri::{AppHandle, Emitter, Runtime, async_runtime};
use tracing::{error, info, warn};

use self::outcome::{FileChecked, Outcome};

/// The event that tells the window how the check of a file ended. Its payload is a `FileChecked`.
const FILE_CHECKED: &str = "file-checked";

/// Checks the file at `path` in the background. The window knows it by `number`.
pub fn start<R: Runtime>(app: AppHandle<R>, number: u32, path: PathBuf) {
    async_runtime::spawn(async move {
        let check = async_runtime::spawn_blocking(move || checks::check_file(&path));
        // The join only fails when the check panicked
        let outcome = check.await.map_or(Outcome::crashed(), Outcome::from);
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
