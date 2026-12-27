//! Files dropped on the window.

use tauri::{DragDropEvent, Manager, Window, WindowEvent};

/// Takes the files that were dropped on `window`.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
        super::add(window.app_handle(), paths.clone());
    }
}
