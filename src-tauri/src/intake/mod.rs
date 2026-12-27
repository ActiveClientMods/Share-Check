//! How files get into the app. They are dropped on the window, chosen in a dialog, or
//! named when the app is started.
//!
//! All ways end in [`add`], which tells the window about the files and starts their checks.

mod added_file;
pub mod choose;
mod drops;
mod start;
mod waiting;

use std::path::PathBuf;

use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tracing::{error, info};

pub use self::drops::on_window_event;
pub use self::start::{on_first_start, on_second_start};

use self::added_file::FileNumbers;
use self::waiting::WaitingFiles;
use crate::checking;

/// The event that tells the window which files were added. Its payload is a list of `AddedFile`.
const FILES_ADDED: &str = "files-added";

/// What the app remembers about added files while it runs.
#[derive(Default)]
pub struct Intake {
    /// Numbers the files.
    numbers: FileNumbers,
    /// The files that came before the window could show them.
    waiting: WaitingFiles,
}

/// Tells the app that the window listens now, so it gets the files that came before.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn window_ready<R: Runtime>(app: AppHandle<R>, intake: State<'_, Intake>) {
    hand_over(&app, &intake.waiting.release());
}

/// Adds files, or keeps them until the window can show them.
fn add<R: Runtime>(app: &AppHandle<R>, paths: Vec<PathBuf>) {
    let paths = app.state::<Intake>().waiting.pass_or_keep(paths);
    hand_over(app, &paths);
}

/// Tells the window about files and starts their checks.
fn hand_over<R: Runtime>(app: &AppHandle<R>, paths: &[PathBuf]) {
    if paths.is_empty() {
        return;
    }
    let files = app.state::<Intake>().numbers.add(paths);
    info!(count = files.len(), "Files were added");
    if let Err(cause) = app.emit(FILES_ADDED, &files) {
        error!(%cause, "Could not tell the window about added files");
    }
    for (file, path) in files.iter().zip(paths) {
        checking::start(app.clone(), file.number, path.clone());
    }
}
