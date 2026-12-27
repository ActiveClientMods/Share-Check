//! Areas on a page that paint reaches.

use std::rc::Rc;

use hayro_interpret::kurbo::{Affine, BezPath, Point, Rect, Shape, Stroke, StrokeOpts, stroke};
use hayro_interpret::{DrawMode, FillRule, StrokeProps};

/// Lines thinner than this, in points, can't hide text.
const THINNEST_BAR: f64 = 3.0;

/// How exactly curves are followed, in points.
const TOLERANCE: f64 = 0.1;

/// A shape on a page.
pub struct Outline {
    /// Its edge.
    path: BezPath,
    /// Which parts count as inside.
    fill: FillRule,
    /// The box around it.
    bounds: Rect,
}

impl Outline {
    /// Creates a shape from its edge on the page.
    pub fn new(path: BezPath, fill: FillRule) -> Self {
        let bounds = path.bounding_box();
        Self { path, fill, bounds }
    }

    /// Returns the shapes that painting a path in this way fills. Thin lines are left out.
    pub fn of_paint(path: &BezPath, mode: &DrawMode, to_page: Affine) -> Vec<Self> {
        let (fill, line) = match mode {
            DrawMode::Fill(fill) => (Some(*fill), None),
            DrawMode::Stroke(line) => (None, Some(line)),
            DrawMode::FillAndStroke(fill, line) => (Some(*fill), Some(line)),
            DrawMode::Invisible => (None, None),
        };
        let inside = fill.map(|fill| Self::new(to_page * path, fill));
        let line = line.and_then(|line| thick_line(path, line, to_page));
        inside.into_iter().chain(line).collect()
    }

    /// Returns whether a point is inside.
    fn contains(&self, point: Point) -> bool {
        if !self.bounds.contains(point) {
            return false;
        }
        let winding = self.path.winding(point);
        match self.fill {
            FillRule::NonZero => winding != 0,
            FillRule::EvenOdd => winding % 2 != 0,
        }
    }
}

/// Where paint in a shape reaches the page: inside the shape and inside all limits.
pub struct Region {
    /// The painted shape.
    outline: Outline,
    /// The shapes that limit where paint can go.
    limits: Vec<Rc<Outline>>,
}

impl Region {
    /// Limits a shape.
    pub fn new(outline: Outline, limits: &[Rc<Outline>]) -> Self {
        Self {
            outline,
            limits: limits.to_vec(),
        }
    }

    /// Returns the box around it, without its limits.
    pub fn bounds(&self) -> Rect {
        self.outline.bounds
    }

    /// Returns whether paint reaches a point.
    pub fn contains(&self, point: Point) -> bool {
        self.outline.contains(point) && self.limits.iter().all(|limit| limit.contains(point))
    }
}

/// Returns the shape of a line on the page if it is thick enough to hide text.
fn thick_line(path: &BezPath, line: &StrokeProps, to_page: Affine) -> Option<Outline> {
    let width = f64::from(line.line_width);
    if width * to_page.determinant().abs().sqrt() < THINNEST_BAR {
        return None;
    }
    let style = Stroke::new(width)
        .with_caps(line.line_cap)
        .with_join(line.line_join)
        .with_miter_limit(line.miter_limit.into())
        .with_dashes(
            line.dash_offset.into(),
            line.dash_array.iter().map(|length| f64::from(*length)),
        );
    let edge = stroke(path, &style, &StrokeOpts::default(), TOLERANCE);
    Some(Outline::new(to_page * edge, FillRule::NonZero))
}
