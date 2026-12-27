//! Share Check, a Windows app that shows what a file would reveal before it is sent.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because WebView2 is missing.
fn main() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}
