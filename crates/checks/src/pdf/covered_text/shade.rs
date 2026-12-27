//! Whether paint hides what is below it, and which colour it has.

use hayro_interpret::pattern::Pattern;
use hayro_interpret::{BlendMode, Paint};

use crate::report::Cover;

/// Paint that lets less than this through hides what is below it.
const OPAQUE: f32 = 0.98;

/// Paint less opaque than this can't be seen.
const INVISIBLE: f32 = 0.02;

/// Colours below this brightness look dark. 0 is black and 1 is white.
const DARK: f32 = 0.3;

/// A highlighter below this brightness hides even black text.
const BLACK: f32 = 0.12;

/// Colours whose red, green and blue differ less than this look the same.
const SAME_COLOR: f32 = 0.05;

/// The red, green and blue of a colour, each from 0 to 1.
pub type Rgb = [f32; 3];

/// How paint that hides text looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    /// Black or close to it.
    Dark,
    /// Any other colour.
    Light,
}

/// Returns how `paint` looks if it hides what is below it.
pub fn hiding_shade(paint: &Paint<'_>, blend_mode: BlendMode) -> Option<Shade> {
    match paint {
        Paint::Color(_) => {
            opaque_color(paint).and_then(|color| shade_of(brightness(color), blend_mode))
        }
        // A gradient fills its whole shape. A tiling can have gaps, so it hides nothing for sure.
        Paint::Pattern(pattern) => (matches!(**pattern, Pattern::Shading(_))
            && blend_mode == BlendMode::Normal)
            .then_some(Shade::Light),
    }
}

/// Returns how opaque paint of this brightness looks, or `None` if text below it shines through.
pub fn shade_of(brightness: f32, blend_mode: BlendMode) -> Option<Shade> {
    match blend_mode {
        BlendMode::Normal if brightness < DARK => Some(Shade::Dark),
        BlendMode::Normal => Some(Shade::Light),
        // These modes only make the page darker, as a highlighter does
        BlendMode::Multiply | BlendMode::Darken if brightness < BLACK => Some(Shade::Dark),
        _ => None,
    }
}

/// Returns whether something with this opacity hides what is below it.
pub fn is_opaque(opacity: f32) -> bool {
    opacity >= OPAQUE
}

/// Returns whether nobody can see this paint.
pub fn is_invisible(paint: &Paint<'_>) -> bool {
    matches!(paint, Paint::Color(color) if color.to_rgba().components()[3] < INVISIBLE)
}

/// Returns the colour of `paint` if it has only one and is opaque.
pub fn opaque_color(paint: &Paint<'_>) -> Option<Rgb> {
    let Paint::Color(color) = paint else {
        return None;
    };
    let [red, green, blue, opacity] = color.to_rgba().components();
    is_opaque(opacity).then_some([red, green, blue])
}

/// Returns what hides text of this colour on this background, if it can't be told apart.
pub fn cover_by_background(text: Rgb, background: Rgb) -> Option<Cover> {
    let looks_same = text
        .iter()
        .zip(background)
        .all(|(one, other)| (one - other).abs() < SAME_COLOR);
    looks_same.then(|| {
        if brightness(background) < DARK {
            Cover::DarkShape
        } else {
            Cover::SameColor
        }
    })
}

/// Returns how bright a colour looks to people, from 0 to 1.
fn brightness([red, green, blue]: Rgb) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
