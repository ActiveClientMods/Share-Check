//! The pixels of images, to see where they hide something.

use hayro_interpret::{BlendMode, Image, ImageData, LumaData};

use super::shade::{Shade, hiding_shade, is_opaque, shade_of};

/// The pixels of an image, to see where it hides what is below it.
pub struct Pixels {
    /// How bright each pixel is. Empty for a stencil, which has one colour.
    brightness: Option<Grid>,
    /// How opaque each pixel is. Images without it are opaque everywhere.
    opacity: Option<Grid>,
    /// How the paint of a stencil looks if it hides what is below it.
    stencil: Option<Shade>,
}

/// Rows of values between 0 and 255.
struct Grid {
    /// The values, row by row.
    values: Vec<u8>,
    /// How many values a row has.
    width: usize,
    /// How many values belong to one pixel, of which the first is taken.
    step: usize,
}

impl Pixels {
    /// Decodes an image. What can't be decoded hides nothing.
    pub fn read(image: &Image<'_, '_>) -> Self {
        let mut pixels = Self {
            brightness: None,
            opacity: None,
            stencil: None,
        };
        match image {
            Image::Stencil(stencil) => stencil.with_stencil(
                |shape, paint| {
                    pixels.stencil = hiding_shade(paint, BlendMode::Normal);
                    pixels.opacity = Some(Grid::from(shape));
                },
                None,
            ),
            Image::Raster(raster) => raster.with_rgba(
                |colors, opacity| {
                    pixels.brightness = Some(Grid::from(colors));
                    pixels.opacity = opacity.map(Grid::from);
                },
                None,
            ),
        }
        pixels
    }

    /// Returns how the image looks at a place if it hides what is below. Both coordinates go from 0 to 1.
    pub fn hiding_shade(&self, across: f64, down: f64, blend_mode: BlendMode) -> Option<Shade> {
        let is_opaque = self
            .opacity
            .as_ref()
            .is_none_or(|grid| grid.at(across, down).is_some_and(is_opaque));
        if !is_opaque {
            return None;
        }
        match &self.brightness {
            Some(grid) => grid
                .at(across, down)
                .and_then(|brightness| shade_of(brightness, blend_mode)),
            None => self.stencil,
        }
    }
}

impl Grid {
    /// Returns the value at a place, from 0 to 1. Both coordinates also go from 0 to 1.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "the place is checked to be inside the grid, which is far smaller than the numbers can count"
    )]
    fn at(&self, across: f64, down: f64) -> Option<f32> {
        if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&down) || self.width == 0 {
            return None;
        }
        let rows = self.values.len() / (self.width * self.step);
        let column = (across * self.width as f64) as usize;
        let row = (down * rows as f64) as usize;
        self.values
            .get((row * self.width + column) * self.step)
            .map(|value| f32::from(*value) / f32::from(u8::MAX))
    }
}

impl From<LumaData> for Grid {
    fn from(data: LumaData) -> Self {
        Self {
            values: data.data,
            width: data.width as usize,
            step: 1,
        }
    }
}

impl From<ImageData> for Grid {
    fn from(data: ImageData) -> Self {
        match data {
            ImageData::Luma(data) => data.into(),
            ImageData::Rgb(data) => Self {
                values: data.data,
                width: data.width as usize,
                step: 3,
            },
        }
    }
}
