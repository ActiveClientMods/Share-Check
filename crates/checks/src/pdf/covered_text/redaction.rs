//! Marks for removal that were never applied.

use hayro_interpret::kurbo::{Affine, Point, Rect};
use hayro_syntax::object::{Array, Dict, Name, Rect as PdfRect};
use hayro_syntax::page::Page;

/// Returns the areas of a page that are marked for removal. `to_page` leads to its upper left corner.
pub fn marks(page: &Page<'_>, to_page: Affine) -> Vec<Rect> {
    let Some(annotations) = page.raw().get::<Array<'_>>(b"Annots") else {
        return Vec::new();
    };
    annotations
        .filter_iter::<Dict<'_>>()
        .filter(|annotation| {
            annotation
                .get::<Name<'_>>(b"Subtype")
                .is_some_and(|kind| kind.as_ref() == b"Redact")
        })
        .flat_map(|annotation| areas(&annotation))
        .map(|area| to_page.transform_rect_bbox(area))
        .collect()
}

/// Returns the areas of one mark. The exact ones are in `QuadPoints`, which not every mark has.
fn areas(annotation: &Dict<'_>) -> Vec<Rect> {
    let numbers: Vec<f64> = annotation
        .get::<Array<'_>>(b"QuadPoints")
        .map(|numbers| numbers.filter_iter::<f32>().map(f64::from).collect())
        .unwrap_or_default();
    // Each area is a list of its four corners, as x and y
    let (quads, _) = numbers.as_chunks::<8>();
    if quads.is_empty() {
        return annotation
            .get::<PdfRect>(b"Rect")
            .map(|area| Rect::new(area.x0, area.y0, area.x1, area.y1))
            .into_iter()
            .collect();
    }
    quads.iter().map(around).collect()
}

/// Returns the smallest rectangle around the corners in `quad`.
fn around(&[x0, y0, x1, y1, x2, y2, x3, y3]: &[f64; 8]) -> Rect {
    Rect::from_points(Point::new(x0, y0), Point::new(x1, y1))
        .union_pt(Point::new(x2, y2))
        .union_pt(Point::new(x3, y3))
}
