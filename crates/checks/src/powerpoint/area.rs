//! Where objects lie on a slide.

/// A rectangle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Area {
    /// Its left edge.
    pub x: f64,
    /// Its upper edge.
    pub y: f64,
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

impl Area {
    /// Returns a rectangle that this one fits into however it is turned around its centre.
    pub fn turned(self) -> Self {
        let size = self.width.hypot(self.height);
        Self {
            x: self.x + (self.width - size) / 2.0,
            y: self.y + (self.height - size) / 2.0,
            width: size,
            height: size,
        }
    }

    /// Returns whether no part of it is on a slide of this width and height.
    pub fn is_beside(self, (width, height): (f64, f64)) -> bool {
        self.x + self.width <= 0.0
            || self.y + self.height <= 0.0
            || self.x >= width
            || self.y >= height
    }
}

/// Leads from the measures inside a group to those of the slide.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    /// How much wider and higher things are on the slide.
    factor: (f64, f64),
    /// How far they are moved.
    offset: (f64, f64),
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            factor: (1.0, 1.0),
            offset: (0.0, 0.0),
        }
    }
}

impl Scale {
    /// Returns where something is on the slide.
    pub fn apply(self, area: Area) -> Area {
        Area {
            x: area.x.mul_add(self.factor.0, self.offset.0),
            y: area.y.mul_add(self.factor.1, self.offset.1),
            width: area.width * self.factor.0,
            height: area.height * self.factor.1,
        }
    }

    /// Returns the scale inside a group that lies at `outside` and calls the same area `inside`.
    pub fn of_group(self, outside: Area, inside: Area) -> Self {
        // A line has no height, which leaves nothing to compare
        let ratio = |outside: f64, inside: f64| {
            if inside == 0.0 { 1.0 } else { outside / inside }
        };
        let own = Self {
            factor: (
                ratio(outside.width, inside.width),
                ratio(outside.height, inside.height),
            ),
            offset: (0.0, 0.0),
        };
        let moved = own.apply(inside);
        let start = self.apply(outside);
        let factor = (self.factor.0 * own.factor.0, self.factor.1 * own.factor.1);
        Self {
            factor,
            offset: (
                start.x - moved.x * self.factor.0,
                start.y - moved.y * self.factor.1,
            ),
        }
    }
}
