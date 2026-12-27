//! The log file. Its rules are in `docs/logging.md`.

mod rolling_file;
pub mod window_entry;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{io, panic};

use tauri::State;
use tracing::level_filters::LevelFilter;
use tracing::{Subscriber, error, info};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt;
use tracing_subscriber::prelude::*;

use self::rolling_file::RollingFile;

/// The most bytes in one log file.
const LARGEST_FILE: u64 = 1024 * 1024;
/// How many older log files are kept besides the current one.
const KEPT_FILES: u32 = 4;
/// The parts of the app that may write to the log. Messages of libraries can quote a file.
const WRITERS: [&str; 3] = ["share_check", "worker", window_entry::TARGET];

/// Where the log file is.
pub struct LogFile(PathBuf);

/// Starts to write the log into `folder`, and returns where the file is.
///
/// The app also works without a log. [`open_log`] then tells the user that there is none.
pub fn start(folder: &Path) -> LogFile {
    let path = folder.join("share-check.log");
    if let Err(cause) = write_to(path.clone()) {
        eprintln!("Could not start the log: {cause}");
    }
    LogFile(path)
}

/// Writes all entries from now on to the file at `path`.
///
/// # Errors
///
/// Fails when the file can't be created or written to.
fn write_to(path: PathBuf) -> io::Result<()> {
    let file = RollingFile::open(path, LARGEST_FILE, KEPT_FILES)?;
    entries_of_the_app(file).init();
    log_panics();
    info!(version = env!("CARGO_PKG_VERSION"), "Share Check started");
    Ok(())
}

/// Writes the entries of the app to `file`, one line each, and leaves out those of libraries.
fn entries_of_the_app(file: RollingFile) -> impl Subscriber + Send + Sync {
    let lines = fmt::layer().with_ansi(false).with_writer(Mutex::new(file));
    let writers = WRITERS.map(|writer| (writer, LevelFilter::INFO));
    tracing_subscriber::registry()
        .with(lines)
        .with(Targets::new().with_targets(writers))
}

/// Logs where a panic happened. Its message is left out, as it can quote a file.
fn log_panics() {
    let print = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        let place = panic.location().map(ToString::to_string);
        error!(place, "The app made a mistake");
        print(panic);
    }));
}

/// Opens the log file in the program that Windows uses for it. Returns whether that worked.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn open_log(file: State<'_, LogFile>) -> bool {
    tauri_plugin_opener::open_path(&file.0, None::<&str>)
        .inspect_err(|cause| error!(%cause, "Could not open the log"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    //! Tests what gets into the log.

    use std::fs;

    use tempfile::tempdir;
    use tracing::subscriber::with_default;

    use super::*;

    /// A log that just started.
    mod given_an_empty_log {
        use super::*;

        #[test]
        fn when_the_app_and_a_library_write_then_only_the_app_is_in_it() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("app.log");
            let file = RollingFile::open(path.clone(), LARGEST_FILE, KEPT_FILES).unwrap();

            with_default(entries_of_the_app(file), || {
                info!("Checked a file");
                error!(target: "worker::workers", "A worker gave no answer");
                error!(target: "hayro_syntax", "wrong text: Erika Muster");
            });

            let log = fs::read_to_string(path).unwrap();
            assert_eq!(log.lines().count(), 2, "{log}");
            assert!(!log.contains("Erika"));
        }
    }
}
