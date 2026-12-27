//! Share Check, a Windows app that shows what a file would reveal before it is sent.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod checking;
mod intake;

/// Opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because WebView2 is missing.
fn main() -> tauri::Result<()> {
    tracing_subscriber::fmt().init();

    let builder = tauri::Builder::default()
        .manage(intake::FileNumbers::default())
        .on_window_event(intake::on_window_event);

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder.run(tauri::generate_context!())
}
