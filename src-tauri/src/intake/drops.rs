//! Files dropped on the window.

use tauri::{DragDropEvent, Emitter, Manager, Window, WindowEvent};
use tracing::error;

/// The event that tells the window whether files are held over it. Its payload is a `bool`.
const FILES_OVER_WINDOW: &str = "files-over-window";

/// Takes the files that were dropped on `window`, and tells the window while they are over it.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::DragDrop(event) = event else {
        return;
    };
    match event {
        DragDropEvent::Enter { .. } => show_target(window, true),
        DragDropEvent::Leave => show_target(window, false),
        DragDropEvent::Drop { paths, .. } => {
            show_target(window, false);
            super::add(window.app_handle(), paths.clone());
        }
        _ => {}
    }
}

/// Tells the window whether to show that files can be dropped.
fn show_target(window: &Window, is_over: bool) {
    if let Err(cause) = window.emit(FILES_OVER_WINDOW, is_over) {
        error!(%cause, "Could not tell the window about files over it");
    }
}
