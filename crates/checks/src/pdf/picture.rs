//! Draws a page as a picture, so the window can show where something was found.

use hayro::hayro_syntax::page::Page;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};
use hayro_interpret::InterpreterSettings;

use super::PdfDocument;
use crate::error::CheckError;

/// The longer side of a picture, in pixels. This is enough to read small print on an A4 page.
const LONGER_SIDE: f32 = 2200.0;

/// Draws the page with this number, starting at 1, as viewers show it. Returns a PNG file.
///
/// # Errors
///
/// Fails when the document has no such page or the picture can't be written.
pub fn draw_page(document: &PdfDocument, number: u32) -> Result<Vec<u8>, CheckError> {
    let page = usize::try_from(number)
        .ok()
        .and_then(|number| document.pdf().pages().get(number.checked_sub(1)?))
        .ok_or(CheckError::NoSuchPage)?;
    render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &picture_settings(page),
    )
    .into_png()
    .map_err(|cause| CheckError::Picture(Box::new(cause)))
}

/// Returns how large the picture of `page` gets. It has a white background, like paper.
fn picture_settings(page: &Page<'_>) -> PixmapSettings {
    let (width, height) = page.render_dimensions();
    let scale = LONGER_SIDE / width.max(height);
    // A very narrow page still needs a pixel in its width. The result is cut to whole pixels
    let scale_of = |side: f32| scale.max(1.5 / side);
    PixmapSettings {
        x_scale: scale_of(width),
        y_scale: scale_of(height),
        bg_color: WHITE,
    }
}
