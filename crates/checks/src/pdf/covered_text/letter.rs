//! A letter on a page, and how much of it is covered.

use hayro_interpret::font::Glyph;
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::kurbo::{Affine, Point, Rect, Shape};

use crate::report::Cover;

/// Letters are described in a square of this size.
const EM: f64 = 1000.0;

/// How wide a letter is when its font doesn't say so, as a part of its size.
const USUAL_WIDTH: f64 = 0.5;

/// How high a letter without an outline is, as a part of its size.
const USUAL_HEIGHT: f64 = 0.7;

/// Where in the box of a letter it is tested, as parts of its width and height.
const TESTED_COLUMNS: [f64; 3] = [0.15, 0.5, 0.85];

/// See [`TESTED_COLUMNS`].
const TESTED_ROWS: [f64; 2] = [0.2, 0.8];

/// The number of points a letter is tested at.
const POINTS: usize = TESTED_COLUMNS.len() * TESTED_ROWS.len();

/// The character for a letter whose meaning the file doesn't say.
pub const UNKNOWN: char = char::REPLACEMENT_CHARACTER;

/// A letter on a page.
pub struct Letter {
    /// What it reads as. A ligature has several characters.
    pub text: String,
    /// Where it starts on its baseline.
    pub start: Point,
    /// Where the next letter would start.
    pub end: Point,
    /// The size of its font on the page, in points.
    pub size: f64,
    /// The box around its ink.
    pub area: Rect,
    /// Whether viewers draw it. Text recognition adds text they don't draw.
    pub is_drawn: bool,
    /// The points it is tested at. It counts as covered when all of them are.
    points: [Point; POINTS],
    /// What covers each of the points.
    covers: [Option<Cover>; POINTS],
}

impl Letter {
    /// Places a letter on the page. `to_page` leads from the square of the letter to the page.
    pub fn new(glyph: &Glyph<'_>, to_page: Affine, is_drawn: bool) -> Self {
        let width = advance(glyph).unwrap_or(USUAL_WIDTH * EM);
        let ink = match glyph {
            Glyph::Outline(glyph) => Some(glyph.outline().bounding_box()),
            Glyph::Type3(_) => None,
        }
        .filter(|ink| ink.width() > 0.0 && ink.height() > 0.0)
        .unwrap_or_else(|| Rect::new(0.0, 0.0, width, USUAL_HEIGHT * EM));

        let start = to_page * Point::ZERO;
        Self {
            text: reading(glyph),
            start,
            end: to_page * Point::new(width, 0.0),
            size: (to_page * Point::new(0.0, EM)).distance(start),
            area: to_page.transform_rect_bbox(ink),
            is_drawn,
            points: tested_points(ink).map(|point| to_page * point),
            covers: [None; POINTS],
        }
    }

    /// Returns what covers all of the letter, if anything does. It is only dark if it is dark everywhere.
    pub fn cover(&self) -> Option<Cover> {
        self.covers.iter().copied().reduce(|one, other| {
            let (one, other) = (one?, other?);
            Some(if one == Cover::DarkShape { other } else { one })
        })?
    }

    /// Asks `cover_at` what covers each point that is still free. Several covers can hide a letter together.
    pub fn cover_with(&mut self, cover_at: impl Fn(Point) -> Option<Cover>) {
        for (point, cover) in self.points.iter().zip(&mut self.covers) {
            if cover.is_none() {
                *cover = cover_at(*point);
            }
        }
    }

    /// Returns whether it is a space.
    pub fn is_space(&self) -> bool {
        self.text.chars().all(char::is_whitespace)
    }
}

/// Returns the points a letter with this box is tested at.
fn tested_points(ink: Rect) -> [Point; POINTS] {
    std::array::from_fn(|index| {
        let column = TESTED_COLUMNS[index % TESTED_COLUMNS.len()];
        let row = TESTED_ROWS[index / TESTED_COLUMNS.len()];
        Point::new(ink.x0 + ink.width() * column, ink.y0 + ink.height() * row)
    })
}

/// Returns how far the next letter is away, if the font says so.
fn advance(glyph: &Glyph<'_>) -> Option<f64> {
    match glyph {
        Glyph::Outline(glyph) => glyph.advance_width(),
        Glyph::Type3(glyph) => glyph.advance_width(),
    }
    .map(f64::from)
}

/// Returns what a letter reads as, or [`UNKNOWN`].
fn reading(glyph: &Glyph<'_>) -> String {
    match glyph.as_unicode() {
        Some(BfString::Char(letter)) => letter.to_string(),
        Some(BfString::String(letters)) => letters,
        None => UNKNOWN.to_string(),
    }
}
