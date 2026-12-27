//! Files chosen in the dialog of Windows.

use tauri::{Manager, Runtime, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tracing::error;

/// Lets the user choose files and takes them. Nothing happens when the dialog is closed.
#[tauri::command]
pub fn choose_files<R: Runtime>(window: WebviewWindow<R>) {
    let app = window.app_handle().clone();
    let dialog = app.dialog().file().set_parent(&window);
    dialog.pick_files(move |files| {
        let paths = files
            .into_iter()
            .flatten()
            .map(FilePath::into_path)
            .filter_map(|path| {
                path.inspect_err(|cause| error!(%cause, "Could not take a chosen file"))
                    .ok()
            });
        super::add(&app, paths.collect());
    });
}
