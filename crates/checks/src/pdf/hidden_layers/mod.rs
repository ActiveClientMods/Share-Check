//! Finds what is on layers that are switched off.
//!
//! Each page is read twice, once as viewers show it and once with all layers switched on. What is only there
//! the second time is hidden.

mod all_shown;
mod layers;

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use hayro_interpret::InterpreterCache;
use hayro_interpret::kurbo::{Point, Rect};

use self::all_shown::with_all_layers;
use self::layers::Layers;
use super::PdfDocument;
use super::covered_text::{Letter, Painter, joined_lines, read_page, settings};
use super::on_page::{page_area, place};
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Gap, Severity};
use crate::text::sample;

/// Finds text and images on layers that are switched off.
pub struct HiddenLayers;

impl Check<PdfDocument> for HiddenLayers {
    fn id(&self) -> CheckId {
        CheckId::HiddenLayers
    }

    fn run(&self, document: &PdfDocument, findings: &mut Findings) -> Result<(), CheckError> {
        let Some(layers) = Layers::of(document) else {
            return Ok(());
        };
        if layers.have_rules() {
            findings.add_gap(Gap::HiddenLayers);
        }
        if !layers.are_any_hidden() {
            return Ok(());
        }
        let Some(all_shown) = with_all_layers(document) else {
            findings.add_gap(Gap::HiddenLayers);
            return Ok(());
        };

        let unreadable_font = Arc::new(AtomicBool::new(false));
        let settings = settings(&unreadable_font);
        // A cache belongs to one document
        let (cache, cache_of_all) = (InterpreterCache::new(), InterpreterCache::new());
        let pages = document.pdf().pages().iter();
        for ((page, page_of_all), number) in pages.zip(all_shown.pdf().pages().iter()).zip(1..) {
            let visible = Visible::on(&read_page(page, &cache, &settings));
            let all = read_page(page_of_all, &cache_of_all, &settings);
            let Some(hidden) = visible.missing_from(&all, page_area(page)) else {
                continue;
            };
            if hidden.has_images {
                findings.add_gap(Gap::TextInImages);
            }
            findings.add(Finding::HiddenLayer {
                names: layers.hidden_on(page),
                severity: if hidden.text.is_some() {
                    Severity::High
                } else {
                    Severity::Medium
                },
                text: hidden.text,
                place: place(page, number, hidden.area),
            });
        }
        if unreadable_font.load(Ordering::Relaxed) {
            findings.add_gap(Gap::UnreadableFonts);
        }
        Ok(())
    }
}

/// What is on a page only when all layers are switched on.
struct Hidden {
    /// The start of the text, if there is any.
    text: Option<String>,
    /// Whether there are images.
    has_images: bool,
    /// The box around all of it.
    area: Rect,
}

/// What viewers show on a page.
struct Visible {
    /// The letters, each with the place where it starts.
    letters: HashSet<(String, [u64; 2])>,
    /// The corners of the images.
    images: HashSet<[[u64; 2]; 2]>,
}

impl Visible {
    /// Remembers what is on a page.
    fn on(page: &Painter) -> Self {
        Self {
            letters: page.letters().iter().map(letter_key).collect(),
            images: page.images().iter().copied().map(image_key).collect(),
        }
    }

    /// Returns what is on the same page with all layers but not here, or `None` when nothing is missing.
    fn missing_from(&self, all: &Painter, page: Rect) -> Option<Hidden> {
        // Nobody sees the text of a text recognition, also not when its layer is switched on
        let lines = joined_lines(all.letters(), |letter| {
            (letter.is_drawn && !self.letters.contains(&letter_key(letter))).then_some(())
        });
        let images: Vec<Rect> = all
            .images()
            .iter()
            .filter(|image| page.overlaps(**image) && !self.images.contains(&image_key(**image)))
            .copied()
            .collect();
        let area = lines
            .iter()
            .map(|line| line.area)
            .chain(images.iter().copied())
            .reduce(|one, other| one.union(other))?;
        let text: Vec<String> = lines.into_iter().map(|line| line.text).collect();
        Some(Hidden {
            text: sample(&text.join("\n")),
            has_images: !images.is_empty(),
            area,
        })
    }
}

/// Returns what tells a letter from all others. The same letter is in exactly the same place both times.
fn letter_key(letter: &Letter) -> (String, [u64; 2]) {
    (letter.text.clone(), point_key(letter.start))
}

/// Returns what tells an image from all others.
fn image_key(image: Rect) -> [[u64; 2]; 2] {
    [
        point_key(Point::new(image.x0, image.y0)),
        point_key(Point::new(image.x1, image.y1)),
    ]
}

/// Returns a point in a form that can be looked up.
fn point_key(point: Point) -> [u64; 2] {
    [point.x.to_bits(), point.y.to_bits()]
}
