//! What is behind a letter when it is painted.

use hayro_interpret::kurbo::{Point, Rect};

use super::region::Region;
use super::shade::Rgb;

/// The colour of an empty page.
const PAPER: Rgb = [1.0, 1.0, 1.0];

/// Something painted on the page.
struct Layer {
    /// Where it is.
    region: Region,
    /// Its colour, or `None` when it isn't the same everywhere or lets something shine through.
    color: Option<Rgb>,
}

/// What was painted on a page so far, the lowest first.
#[derive(Default)]
pub struct Background {
    /// Everything painted except letters.
    layers: Vec<Layer>,
}

impl Background {
    /// Adds something on top. `color` is `None` when it isn't known.
    pub fn add(&mut self, region: Region, color: Option<Rgb>) {
        self.layers.push(Layer { region, color });
    }

    /// Returns a function that tells the colour at points in `area`, or `None` when it isn't known.
    pub fn colors_in(&self, area: Rect) -> impl Fn(Point) -> Option<Rgb> {
        let layers: Vec<&Layer> = self
            .layers
            .iter()
            .rev()
            .filter(|layer| layer.region.bounds().overlaps(area))
            .collect();
        move |point| {
            layers
                .iter()
                .find(|layer| layer.region.contains(point))
                .map_or(Some(PAPER), |layer| layer.color)
        }
    }
}
