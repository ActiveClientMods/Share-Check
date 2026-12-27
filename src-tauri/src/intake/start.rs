//! Files named when the app is started, as the entry in the Explorer menu does.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager, Runtime};
use tracing::warn;

/// Takes the files that this start of the app names.
///
/// # Errors
///
/// Fails when Windows doesn't say in which folder the app was started.
pub fn on_first_start<R: Runtime>(app: &AppHandle<R>) -> std::io::Result<()> {
    super::add(app, named_files(env::args_os(), &env::current_dir()?));
    Ok(())
}

/// Takes the files that another start of the app names, and brings the window to the front.
pub fn on_second_start<R: Runtime>(app: &AppHandle<R>, arguments: Vec<String>, folder: &Path) {
    super::add(app, named_files(arguments, folder));
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Err(cause) = window.unminimize().and_then(|()| window.set_focus()) {
        warn!(%cause, "Could not bring the window to the front");
    }
}

/// Returns the full paths of the files in `arguments`. The first one is the app itself.
fn named_files<A: Into<OsString>>(
    arguments: impl IntoIterator<Item = A>,
    folder: &Path,
) -> Vec<PathBuf> {
    arguments
        .into_iter()
        .skip(1)
        .map(|path| folder.join(path.into()))
        .collect()
}

#[cfg(test)]
mod tests {
    //! Tests which files a start names.

    use super::*;

    /// A start that names files.
    mod given_a_start_with_files {
        use super::*;

        #[test]
        fn when_the_files_are_taken_then_short_names_belong_to_the_folder_of_the_start() {
            let files = named_files(
                ["share-check.exe", "offer 1.pdf", r"D:\b.pdf"],
                Path::new(r"C:\a"),
            );

            assert_eq!(
                files,
                [
                    PathBuf::from(r"C:\a\offer 1.pdf"),
                    PathBuf::from(r"D:\b.pdf")
                ]
            );
        }
    }

    /// A start from the Start menu.
    mod given_a_start_without_files {
        use super::*;

        #[test]
        fn when_the_files_are_taken_then_there_are_none() {
            assert!(named_files(["share-check.exe"], Path::new(r"C:\a")).is_empty());
        }
    }
}
