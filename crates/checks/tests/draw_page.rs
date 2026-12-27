//! Tests the pictures of pages.

use std::fs;

use checks::{CheckError, Finding, Place, check_bytes, draw_page};
use tempfile::tempdir;
use test_files::pdf::{Box, Page, build};

/// The area of a black bar over the name on the page.
const BAR: Box = [70.0, 696.0, 80.0, 14.0];

/// Draws the page with this number of a document.
#[expect(clippy::unwrap_used, reason = "only tests use it")]
fn draw(document: &[u8], number: u32) -> Result<Picture, CheckError> {
    let folder = tempdir().unwrap();
    let path = folder.path().join("offer.pdf");
    fs::write(&path, document).unwrap();
    draw_page(&path, number).map(|png| Picture::read(&png))
}

/// A picture that was read again.
struct Picture {
    /// Its width in pixels.
    width: usize,
    /// Its height in pixels.
    height: usize,
    /// The red, green and blue part of each pixel, row by row.
    pixels: Vec<u8>,
}

impl Picture {
    /// Reads a PNG file.
    #[expect(clippy::unwrap_used, reason = "only tests use it")]
    fn read(png: &[u8]) -> Self {
        let mut reader = png::Decoder::new(std::io::Cursor::new(png))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgb);
        Self {
            width: info.width as usize,
            height: info.height as usize,
            pixels,
        }
    }

    /// Returns the colour at a place, given as parts of the width and height from the upper left corner.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "pictures of tests are small"
    )]
    fn color_at(&self, left: f64, top: f64) -> &[u8] {
        let column = (left * self.width as f64) as usize;
        let row = (top * self.height as f64) as usize;
        let start = 3 * (row * self.width + column);
        &self.pixels[start..start + 3]
    }
}

/// A page with a bar over a name.
mod given_a_page_with_covered_text {
    use super::*;

    /// The colour of the bar.
    const BLACK: [u8; 3] = [0, 0, 0];
    /// The colour of the paper.
    const WHITE: [u8; 3] = [255, 255, 255];

    #[test]
    fn when_it_is_drawn_then_the_bar_is_where_the_finding_says_however_the_page_is_turned() {
        for degrees in [0, 90, 180, 270] {
            for part in [None, Some([50.0, 400.0, 300.0, 400.0])] {
                let mut page = Page::new()
                    .text(72.0, 700.0, "Erika Muster")
                    .bar(BAR, 0.0)
                    .rotated(degrees);
                if let Some(part) = part {
                    page = page.cropped(part);
                }
                let document = build(vec![page]);
                let report = check_bytes(document.clone()).unwrap();
                let [
                    Finding::CoveredText {
                        place:
                            Place::Page {
                                area, page_size, ..
                            },
                        ..
                    },
                ] = report.findings.as_slice()
                else {
                    panic!("expected one finding, got {:?}", report.findings);
                };

                let picture = draw(&document, 1).unwrap();

                let left = (area.left + area.width / 2.0) / page_size.width;
                let top = (area.top + area.height / 2.0) / page_size.height;
                let case = format!("turned by {degrees}, showing {part:?}");
                assert_eq!(picture.color_at(left, top), BLACK, "{case}");
                assert_eq!(picture.color_at(0.01, 0.01), WHITE, "{case}");
                assert_eq!(picture.width.max(picture.height), 2200, "{case}");
            }
        }
    }
}

/// A document with one page.
mod given_a_document_with_one_page {
    use super::*;

    #[test]
    fn when_another_page_is_asked_for_then_there_is_none() {
        let document = build(vec![Page::new()]);

        for number in [0, 2, u32::MAX] {
            assert!(matches!(
                draw(&document, number),
                Err(CheckError::NoSuchPage)
            ));
        }
    }
}

/// A page that is much longer than wide.
mod given_a_very_narrow_page {
    use super::*;

    #[test]
    fn when_it_is_drawn_then_there_is_still_a_picture() {
        let document = build(vec![Page::new().cropped([0.0, 0.0, 0.1, 842.0])]);

        let picture = draw(&document, 1).unwrap();

        assert!(picture.width >= 1);
    }
}
