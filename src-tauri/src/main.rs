//! Share Check, a Windows app that shows what a file would reveal before it is sent.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod checking;
mod intake;
mod log;

use std::env;
use std::path::Path;

use tauri::Manager;
use worker::{Limits, Workers};

/// Checks one file as a worker, or opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because WebView2 is missing.
fn main() -> tauri::Result<()> {
    if env::args_os()
        .nth(1)
        .is_some_and(|argument| argument == worker::ARGUMENT)
    {
        return Ok(worker::serve(checks::check_file)?);
    }

    let builder = tauri::Builder::default()
        // Has to be the first plugin, as it ends a second start before anything else happens
        .plugin(tauri_plugin_single_instance::init(
            |app, arguments, folder| {
                intake::on_second_start(app, arguments, Path::new(&folder));
            },
        ))
        .plugin(tauri_plugin_dialog::init())
        .manage(intake::Intake::default())
        .invoke_handler(tauri::generate_handler![
            intake::check_again,
            intake::choose::choose_files,
            intake::remove_files,
            intake::window_ready,
            log::open_log,
            log::window_entry::write_log
        ])
        .on_window_event(intake::on_window_event)
        .setup(|app| {
            app.manage(log::start(&app.path().app_log_dir()?));
            app.manage(Workers::new(env::current_exe()?, Limits::default()));
            Ok(intake::on_first_start(app.handle())?)
        });

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder.run(tauri::generate_context!())
}
