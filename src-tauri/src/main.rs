//! Share Check, a Windows app that shows what a file would reveal before it is sent.

// A release build opens no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod checking;
mod intake;
mod log;
mod pages;
mod window;

use std::env;
use std::path::Path;

use tauri::Manager;
use worker::{Limits, Task, Workers};

/// Works on one file as a worker, or opens the window and runs the app until it is closed.
///
/// # Errors
///
/// Fails when Tauri can't start, for example because WebView2 is missing.
fn main() -> tauri::Result<()> {
    if let Some(task) = Task::from_arguments(env::args_os().skip(1)) {
        return Ok(worker::serve(task, checks::check_file, checks::draw_page)?);
    }

    let builder = tauri::Builder::default()
        // Has to be the first plugin, as it ends a second start before anything else happens
        .plugin(tauri_plugin_single_instance::init(
            |app, arguments, folder| {
                intake::on_second_start(app, arguments, Path::new(&folder));
            },
        ))
        .plugin(tauri_plugin_dialog::init())
        .manage(checking::chosen_options::ChosenOptions::default())
        .manage(intake::Intake::default())
        .manage(pages::LatestPage::default())
        .invoke_handler(tauri::generate_handler![
            checking::chosen_options::search_personal_data,
            intake::check_again,
            intake::choose::choose_files,
            intake::remove_files,
            intake::reveal_secret,
            intake::window_ready,
            log::open_log,
            log::window_entry::write_log,
            pages::draw_page
        ])
        .on_window_event(intake::on_window_event)
        .setup(|app| {
            app.manage(log::start(&app.path().app_log_dir()?));
            app.manage(Workers::new(env::current_exe()?, Limits::default()));
            intake::on_first_start(app.handle())?;
            window::open(app)
        });

    #[cfg(feature = "e2e")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());

    builder.run(tauri::generate_context!())
}
