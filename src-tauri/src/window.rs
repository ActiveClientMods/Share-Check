//! Opens the window. `WebView2`, the part of Windows that shows it, talks to Microsoft by itself. Here
//! it is told not to, as far as it can be.

use std::path::Path;
use std::sync::mpsc;

use tauri::{App, Manager, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Environment,
    ICoreWebView2EnvironmentOptions,
};
use webview2_com::{
    CoTaskMemPWSTR, CoreWebView2EnvironmentOptions, CreateCoreWebView2EnvironmentCompletedHandler,
    wait_with_pump,
};
use windows::Win32::Globalization::{
    GetUserDefaultUILanguage, LCIDToLocaleName, LOCALE_ALLOW_NEUTRAL_NAMES,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

/// What the browser in the window is started with. The first line is what Tauri uses when nothing else
/// is set. It turns off menus of the browser and `SmartScreen`, which sends addresses to Microsoft. The
/// others turn off downloading parts of the browser and looking for a proxy in the network.
const BROWSER_ARGUMENTS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",
    " --disable-background-networking --disable-component-update",
    " --no-proxy-server",
);

/// The longest name of a language in Windows, with the zero at its end.
const LONGEST_LANGUAGE: usize = 85;

/// Opens the window that is described in `tauri.conf.json`.
///
/// # Errors
///
/// Fails when `WebView2` is missing or can't start.
pub fn open(app: &App) -> Result<(), Box<dyn std::error::Error>> {
    // SAFETY: This is the main thread. Its windows need the same kind of COM.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
    let environment = browser_environment(&app.path().app_local_data_dir()?)?;
    for window in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, window)?
            .with_environment(environment.clone())
            .build()?;
    }
    Ok(())
}

/// Starts `WebView2`, which keeps its data in `folder`. Tauri can't turn off its crash reports, and they
/// could hold what was found in a file. So the app starts it instead of Tauri.
///
/// # Errors
///
/// Fails when `WebView2` is missing or can't start.
fn browser_environment(folder: &Path) -> webview2_com::Result<ICoreWebView2Environment> {
    let options = CoreWebView2EnvironmentOptions::default();
    // SAFETY: Nothing else uses the options yet.
    unsafe {
        options.set_additional_browser_arguments(BROWSER_ARGUMENTS.to_owned());
        options.set_language(windows_language());
        // Keeps crash reports on this computer
        options.set_is_custom_crash_reporting_enabled(true);
    }
    let folder = CoTaskMemPWSTR::from(folder.to_string_lossy().as_ref());
    let (sender, receiver) = mpsc::channel();
    let handler =
        CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |status, created| {
            // Only fails when nobody waits any more
            let _ = sender.send(status.map(|()| created));
            Ok(())
        }));
    // SAFETY: This is the main thread, and the folder lives until the call returns.
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            None,
            *folder.as_ref().as_pcwstr(),
            &ICoreWebView2EnvironmentOptions::from(options),
            &handler,
        )?;
    }
    wait_with_pump(receiver)??.ok_or(webview2_com::Error::TaskCanceled)
}

/// Returns the language of Windows, such as "de-DE". `WebView2` would use that of the region instead.
fn windows_language() -> String {
    let mut name = [0; LONGEST_LANGUAGE];
    // SAFETY: Windows gets the length of the text together with it.
    let length = unsafe {
        LCIDToLocaleName(
            u32::from(GetUserDefaultUILanguage()),
            Some(&mut name),
            LOCALE_ALLOW_NEUTRAL_NAMES,
        )
    };
    let end = usize::try_from(length).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(&name[..end])
}
