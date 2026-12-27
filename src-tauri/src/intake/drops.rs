//! Files dropped on the window.

use tauri::{DragDropEvent, Emitter, Manager, Window, WindowEvent};
use tracing::{error, info};

use super::FileNumbers;
use crate::checking;

/// The event that tells the window which files were added. Its payload is a list of `AddedFile`.
const FILES_ADDED: &str = "files-added";

/// Takes the files that were dropped on `window`, tells the window about them and checks them.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event else {
        return;
    };
    let files = window.state::<FileNumbers>().add(paths);
    info!(count = files.len(), "Files were dropped");
    if let Err(cause) = window.emit_to(window.label(), FILES_ADDED, &files) {
        error!(%cause, "Could not tell the window about dropped files");
    }
    for (file, path) in files.iter().zip(paths) {
        checking::start(window.app_handle().clone(), file.number, path.clone());
    }
}
