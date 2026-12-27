//! What the user wants checks to look for.

use std::sync::atomic::{AtomicBool, Ordering};

use checks::Options;
use tauri::State;
use tracing::info;

/// What the user wants checks to look for besides what they always do. The window keeps the choice and says
/// it before the first file is checked.
#[derive(Default)]
pub struct ChosenOptions {
    /// Whether to look for data about people in logs.
    personal_data: AtomicBool,
}

impl ChosenOptions {
    /// Returns the options for the next check.
    pub fn get(&self) -> Options {
        Options {
            personal_data: self.personal_data.load(Ordering::Relaxed),
        }
    }
}

/// Sets whether checks from now on look for data about people in logs.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands get their arguments by value"
)]
pub fn search_personal_data(options: State<'_, ChosenOptions>, is_on: bool) {
    options.personal_data.store(is_on, Ordering::Relaxed);
    info!(is_on, "Search for personal data in logs");
}
