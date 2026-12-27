//! Finds text that is still in a PDF although something covers it.
//!
//! The pages are painted in memory without drawing anything. Each letter is kept with its place.
//! Whatever is painted later and is opaque marks the letters below it as covered. Letters in the
//! colour of their background are marked as well.

mod background;
mod letter;
mod lines;
mod painter;
mod pixels;
mod redaction;
mod region;
mod shade;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use hayro_interpret::kurbo::Rect;
use hayro_interpret::{
    Context, InterpreterCache, InterpreterSettings, InterpreterWarning, TransformExt,
    interpret_page,
};
use hayro_syntax::page::Page;

use self::lines::CoveredLine;
use self::painter::Painter;
use super::PdfDocument;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Gap, PageArea, PageSize, Place};

/// How many millimetres a point has, the unit of length in PDF files.
const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

/// Finds text under bars, other shapes and images, and text that is only marked for removal.
pub struct CoveredText;

impl Check<PdfDocument> for CoveredText {
    fn id(&self) -> CheckId {
        CheckId::CoveredText
    }

    fn run(&self, document: &PdfDocument, findings: &mut Findings) -> Result<(), CheckError> {
        let unreadable_font = Arc::new(AtomicBool::new(false));
        let settings = settings(&unreadable_font);
        let cache = InterpreterCache::new();
        for (page, number) in document.pdf().pages().iter().zip(1..) {
            check_page(page, number, &cache, &settings, findings);
        }
        if unreadable_font.load(Ordering::Relaxed) {
            findings.add_gap(Gap::UnreadableFonts);
        }
        if document.has_layers() {
            findings.add_gap(Gap::HiddenLayers);
        }
        Ok(())
    }
}

/// Returns settings that note in `unreadable_font` when a font can't be read.
fn settings(unreadable_font: &Arc<AtomicBool>) -> InterpreterSettings {
    let unreadable_font = Arc::clone(unreadable_font);
    InterpreterSettings {
        warning_sink: Arc::new(move |warning| {
            if matches!(warning, InterpreterWarning::UnsupportedFont) {
                unreadable_font.store(true, Ordering::Relaxed);
            }
        }),
        ..InterpreterSettings::default()
    }
}

/// Adds the covered text of `page` to `findings`.
fn check_page<'a>(
    page: &Page<'a>,
    number: u32,
    cache: &InterpreterCache<'a>,
    settings: &InterpreterSettings,
    findings: &mut Findings,
) {
    let (width, height) = page.render_dimensions();
    let area = Rect::new(0.0, 0.0, width.into(), height.into());
    // From here on all places are in points from the upper left corner of the page as viewers show it
    let to_page = page.initial_transform(true).to_kurbo();

    let mut context = Context::new(to_page, area, cache, page.xref(), settings.clone());
    let mut painter = Painter::new(area);
    interpret_page(page, &mut context, &mut painter);
    painter.mark_redactions(&redaction::marks(page, to_page));

    if painter.has_images() {
        findings.add_gap(Gap::TextInImages);
    }
    for line in lines::covered_lines(painter.letters()) {
        findings.add(finding(line, number, area));
    }
}

/// Returns the finding for a covered line on the page with this number and area.
fn finding(line: CoveredLine, page: u32, page_area: Rect) -> Finding {
    let millimetres = |points: f64| (points * MILLIMETRES_PER_POINT * 10.0).round() / 10.0;
    Finding::CoveredText {
        text: line.text,
        cover: line.cover,
        severity: line.cover.severity(),
        place: Place::Page {
            page,
            area: PageArea {
                left: millimetres(line.area.x0),
                top: millimetres(line.area.y0),
                width: millimetres(line.area.width()),
                height: millimetres(line.area.height()),
            },
            page_size: PageSize {
                width: millimetres(page_area.width()),
                height: millimetres(page_area.height()),
            },
        },
    }
}
