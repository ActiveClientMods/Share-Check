//! Places on the earth.

/// A place on the earth in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinates {
    /// How far north. It is negative in the south.
    pub latitude: f64,
    /// How far east. It is negative in the west.
    pub longitude: f64,
}

impl Coordinates {
    /// Returns the place, or `None` when there is no such one. Cameras without a signal write zeros.
    pub fn new(latitude: f64, longitude: f64) -> Option<Self> {
        let is_valid = latitude.abs() <= 90.0
            && longitude.abs() <= 180.0
            && (latitude != 0.0 || longitude != 0.0);
        is_valid.then_some(Self {
            latitude,
            longitude,
        })
    }
}

/// Returns degrees, minutes and seconds as one number. South and west are negative.
pub fn degrees(parts: impl IntoIterator<Item = f64>, direction: char) -> f64 {
    let degrees: f64 = parts
        .into_iter()
        .zip([1.0, 60.0, 3600.0])
        .map(|(part, divisor)| part / divisor)
        .sum();
    if matches!(direction.to_ascii_uppercase(), 'S' | 'W') {
        -degrees
    } else {
        degrees
    }
}

/// Reads one direction as XMP writes it, such as `50,56.4768N` or `50,56,28N`.
pub fn read_xmp_degrees(text: &str) -> Option<f64> {
    let direction = text.chars().last()?;
    let parts: Result<Vec<f64>, _> = text
        .trim_end_matches(direction)
        .split(',')
        .map(str::parse)
        .collect();
    Some(degrees(parts.ok()?, direction))
}

#[cfg(test)]
mod tests {
    //! Tests that places are read right.

    use super::*;

    /// Places in the format of XMP.
    mod given_degrees_in_xmp {
        use super::*;

        #[test]
        fn when_they_are_read_then_south_and_west_are_negative() {
            assert_eq!(read_xmp_degrees("50,30N"), Some(50.5));
            assert_eq!(read_xmp_degrees("50,30,0S"), Some(-50.5));
            assert_eq!(read_xmp_degrees("6,57.0W"), Some(-6.95));
        }

        #[test]
        fn when_they_make_no_sense_then_there_are_none() {
            for text in ["", "N", "a,bN", "50;30N"] {
                assert_eq!(read_xmp_degrees(text), None, "for {text}");
            }
        }
    }

    /// Places that are on no map.
    mod given_a_place_that_does_not_exist {
        use super::*;

        #[test]
        fn when_it_is_made_then_there_is_none() {
            assert_eq!(Coordinates::new(0.0, 0.0), None);
            assert_eq!(Coordinates::new(91.0, 5.0), None);
            assert_eq!(Coordinates::new(f64::NAN, 5.0), None);
        }
    }
}
