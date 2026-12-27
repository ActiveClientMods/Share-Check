//! How files get into the app. They are dropped on the window, chosen in a dialog, or
//! named when the app is started.
//!
//! All ways end in [`add`], which tells the window about the files and starts their checks.

mod added_file;
pub mod choose;
mod drops;
mod kept_files;
mod start;
mod waiting;

use std::path::PathBuf;

use checks::Secrets;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tracing::{error, info};

pub use self::drops::on_window_event;
pub use self::start::{on_first_start, on_second_start};

use self::kept_files::KeptFiles;
use self::waiting::WaitingFiles;
use crate::checking;

/// The event that tells the window which files were added. Its payload is a list of `AddedFile`.
const FILES_ADDED: &str = "files-added";

/// What the app remembers about added files while it runs.
#[derive(Default)]
pub struct Intake {
    /// The files in the list of the window.
    files: KeptFiles,
    /// The files that came before the window could show them.
    waiting: WaitingFiles,
}

impl Intake {
    /// Returns where the file with this number is, if it is still in the list.
    pub fn path(&self, number: u32) -> Option<PathBuf> {
        self.files.path(number)
    }

    /// Keeps the secrets that a check found in the file with this number.
    pub fn keep_secrets(&self, number: u32, secrets: Secrets) {
        self.files.keep_secrets(number, secrets);
    }
}

/// Tells the app that the window listens now, so it gets the files that came before.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn window_ready<R: Runtime>(app: AppHandle<R>, intake: State<'_, Intake>) {
    hand_over(&app, intake.waiting.release());
}

/// Reads files from the disk and checks them once more.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn check_again<R: Runtime>(app: AppHandle<R>, numbers: Vec<u32>) {
    info!(count = numbers.len(), "Files are checked again");
    start_checks(&app, numbers);
}

/// Returns one secret of a file, as the user wants to see it. There is none when the file was checked again
/// or removed meanwhile.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn reveal_secret(intake: State<'_, Intake>, number: u32, secret: u32) -> Option<String> {
    intake.files.secret(number, secret)
}

/// Forgets files that the user removed from the list. The files on the disk stay as they are.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn remove_files(intake: State<'_, Intake>, numbers: Vec<u32>) {
    intake.files.remove(&numbers);
    info!(count = numbers.len(), "Files were removed from the list");
}

/// Adds files, or keeps them until the window can show them.
fn add<R: Runtime>(app: &AppHandle<R>, paths: Vec<PathBuf>) {
    let paths = app.state::<Intake>().waiting.pass_or_keep(paths);
    hand_over(app, paths);
}

/// Tells the window about files and starts their checks.
fn hand_over<R: Runtime>(app: &AppHandle<R>, paths: Vec<PathBuf>) {
    if paths.is_empty() {
        return;
    }
    let files = app.state::<Intake>().files.add(paths);
    info!(count = files.len(), "Files were added");
    if let Err(cause) = app.emit(FILES_ADDED, &files) {
        error!(%cause, "Could not tell the window about added files");
    }
    start_checks(app, files.into_iter().map(|file| file.number));
}

/// Starts the checks of the files with these numbers.
fn start_checks<R: Runtime>(app: &AppHandle<R>, numbers: impl IntoIterator<Item = u32>) {
    let intake = app.state::<Intake>();
    for number in numbers {
        intake
            .files
            .check(number, |path| checking::start(app.clone(), number, path));
    }
}
