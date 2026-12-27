//! Where things are on a page, as viewers show it.

use hayro_interpret::TransformExt;
use hayro_interpret::kurbo::{Affine, Rect};
use hayro_syntax::object::{Array, Dict, Rect as PdfRect};
use hayro_syntax::page::Page;

use crate::report::{PageArea, PageSize, Place};

/// How many millimetres a point has, the unit of length in PDF files.
const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

/// Returns the area of `page` in points, starting at its upper left corner.
pub fn page_area(page: &Page<'_>) -> Rect {
    let (width, height) = page.render_dimensions();
    Rect::new(0.0, 0.0, width.into(), height.into())
}

/// Returns what leads from the places inside the file to points from the upper left corner of `page`.
pub fn to_page(page: &Page<'_>) -> Affine {
    page.initial_transform(true).to_kurbo()
}

/// Returns the place of an area in points on the page with this number.
pub fn place(page: &Page<'_>, number: u32, area: Rect) -> Place {
    let page_area = page_area(page);
    let millimetres = |points: f64| (points * MILLIMETRES_PER_POINT * 10.0).round() / 10.0;
    // Some things hang over the edge
    let area = area.intersect(page_area);
    Place::Page {
        page: number,
        area: PageArea {
            left: millimetres(area.x0),
            top: millimetres(area.y0),
            width: millimetres(area.width()),
            height: millimetres(area.height()),
        },
        page_size: PageSize {
            width: millimetres(page_area.width()),
            height: millimetres(page_area.height()),
        },
    }
}

/// Returns the annotations of `page`, such as comments, links and marks.
pub fn annotations<'a>(page: &Page<'a>) -> Vec<Dict<'a>> {
    page.raw()
        .get::<Array<'_>>(b"Annots")
        .map(|annotations| annotations.filter_iter().collect())
        .unwrap_or_default()
}

/// Returns the rectangle of an annotation as it is in the file, if it has one.
pub fn rectangle(annotation: &Dict<'_>) -> Option<Rect> {
    let area = annotation.get::<PdfRect>(b"Rect")?;
    Some(Rect::new(area.x0, area.y0, area.x1, area.y1).abs())
}
