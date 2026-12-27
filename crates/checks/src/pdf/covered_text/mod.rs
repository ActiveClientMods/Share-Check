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

use hayro_interpret::{
    Context, InterpreterCache, InterpreterSettings, InterpreterWarning, interpret_page,
};
use hayro_syntax::page::Page;

pub use self::letter::Letter;
pub use self::lines::joined_lines;
pub use self::painter::Painter;
use super::PdfDocument;
use super::on_page::{page_area, place, to_page};
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Gap};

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
        Ok(())
    }
}

/// Returns settings that note in `unreadable_font` when a font can't be read.
pub fn settings(unreadable_font: &Arc<AtomicBool>) -> InterpreterSettings {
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

/// Returns what is painted on `page`. All places are in points from the upper left corner of the page as
/// viewers show it.
pub fn read_page<'a>(
    page: &Page<'a>,
    cache: &InterpreterCache<'a>,
    settings: &InterpreterSettings,
) -> Painter {
    let area = page_area(page);
    let mut context = Context::new(to_page(page), area, cache, page.xref(), settings.clone());
    let mut painter = Painter::new(area);
    interpret_page(page, &mut context, &mut painter);
    painter
}

/// Adds the covered text of `page` to `findings`.
fn check_page<'a>(
    page: &Page<'a>,
    number: u32,
    cache: &InterpreterCache<'a>,
    settings: &InterpreterSettings,
    findings: &mut Findings,
) {
    let mut painter = read_page(page, cache, settings);
    painter.mark_redactions(&redaction::marks(page, to_page(page)));

    if !painter.images().is_empty() {
        findings.add_gap(Gap::TextInImages);
    }
    for line in lines::covered_lines(painter.letters()) {
        findings.add(Finding::CoveredText {
            text: line.text,
            cover: line.kind,
            severity: line.kind.severity(),
            place: place(page, number, line.area),
        });
    }
}
