//! Pictures of pages, so the window can show where something was found.

use std::sync::{Mutex, PoisonError};

use tauri::ipc::Response;
use tauri::{AppHandle, Manager, Runtime, State, async_runtime};
use tokio::task::AbortHandle;
use tracing::warn;
use worker::Workers;

use crate::intake::Intake;

/// The page that is being drawn. The window only shows one, so a new one stops it.
#[derive(Default)]
pub struct LatestPage(Mutex<Option<AbortHandle>>);

impl LatestPage {
    /// Stops the page that is still being drawn and remembers the new one.
    fn replace(&self, page: AbortHandle) {
        let earlier = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(page);
        if let Some(earlier) = earlier {
            earlier.abort();
        }
    }
}

/// Draws a page of a file as it is on the disk now. Returns a PNG file, or nothing when that didn't
/// work or the window asked for another page meanwhile.
#[tauri::command]
pub async fn draw_page<R: Runtime>(
    app: AppHandle<R>,
    latest: State<'_, LatestPage>,
    number: u32,
    page: u32,
) -> tauri::Result<Response> {
    let Some(path) = app.state::<Intake>().path(number) else {
        return Ok(Response::new(Vec::new()));
    };
    let drawing = async_runtime::spawn(async move {
        app.state::<Workers>()
            .draw_page(&path, page)
            .await
            .inspect_err(|failure| warn!(number, page, ?failure, "Could not draw a page"))
            .unwrap_or_default()
    });
    latest.replace(drawing.inner().abort_handle());
    match drawing.await {
        Err(tauri::Error::JoinError(cause)) if cause.is_cancelled() => {
            Ok(Response::new(Vec::new()))
        }
        picture => Ok(Response::new(picture?)),
    }
}
