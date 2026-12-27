//! Points in time, which each file format writes in its own way.

/// Returns a point in time the way the window shows it, such as `2026-12-27 10:03 +01:00`.
///
/// Reads the format of PDF files, `D:20261227100300+01'00'`, and that of XML,
/// `2026-12-27T10:03:00+01:00`. Seconds are left out. Returns `None` for any other text.
pub fn read_date(text: &str) -> Option<String> {
    let (day, rest) = match text.strip_prefix("D:") {
        Some(text) => text.split_at_checked(8)?,
        None => text.split_once('T')?,
    };
    let (clock, zone) = rest.split_at(rest.find(['Z', '+', '-']).unwrap_or(rest.len()));
    let (day, clock) = (digits(day), digits(clock));
    let day = format!("{}-{}-{}", day.get(..4)?, day.get(4..6)?, day.get(6..8)?);
    let (Some(hour), Some(minute)) = (clock.get(..2), clock.get(2..4)) else {
        return Some(day);
    };
    Some(format!("{day} {hour}:{minute}{}", read_zone(zone)?))
}

/// Does the same with a date from a camera, `2026:12:27 10:03:00`. Its time zone is written apart from it.
/// Cameras that don't know the date write zeros, which is no date either.
pub fn read_exif_date(text: &str, zone: Option<&str>) -> Option<String> {
    let (day, clock) = text.split_once(' ')?;
    if day.starts_with("0000") {
        return None;
    }
    read_date(&format!("{day}T{clock}{}", zone.unwrap_or_default()))
}

/// Returns the difference to the time in Greenwich, with a space in front. An unknown one is empty.
fn read_zone(zone: &str) -> Option<String> {
    let numbers = digits(zone);
    match zone.chars().next() {
        None => Some(String::new()),
        Some('Z') => Some(" +00:00".to_owned()),
        Some(sign) => {
            let minutes = numbers.get(2..4).unwrap_or("00");
            Some(format!(" {sign}{}:{minutes}", numbers.get(..2)?))
        }
    }
}

/// Returns only the digits of `text`.
fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    //! Tests that dates of all formats look the same.

    use super::*;

    /// The same moment in both formats.
    mod given_a_date {
        use super::*;

        #[test]
        fn when_it_has_a_time_zone_then_both_formats_read_the_same() {
            for text in ["D:20261227100300+01'00'", "2026-12-27T10:03:00.5+01:00"] {
                assert_eq!(read_date(text).as_deref(), Some("2026-12-27 10:03 +01:00"));
            }
        }

        #[test]
        fn when_it_is_the_time_in_greenwich_then_both_formats_read_the_same() {
            for text in ["D:20261227100300Z00'00'", "2026-12-27T10:03Z"] {
                assert_eq!(read_date(text).as_deref(), Some("2026-12-27 10:03 +00:00"));
            }
        }

        #[test]
        fn when_parts_are_missing_then_the_others_are_read() {
            assert_eq!(read_date("D:20261227").as_deref(), Some("2026-12-27"));
            assert_eq!(
                read_date("D:202612271003").as_deref(),
                Some("2026-12-27 10:03")
            );
        }
    }

    /// Dates from a camera.
    mod given_the_date_of_a_photo {
        use super::*;

        #[test]
        fn when_it_is_read_then_the_time_zone_is_added_if_it_is_known() {
            let date = "2026:12:27 10:03:00";

            assert_eq!(
                read_exif_date(date, None).as_deref(),
                Some("2026-12-27 10:03")
            );
            assert_eq!(
                read_exif_date(date, Some("+01:00")).as_deref(),
                Some("2026-12-27 10:03 +01:00")
            );
        }

        #[test]
        fn when_the_camera_did_not_know_it_then_there_is_none() {
            assert_eq!(read_exif_date("0000:00:00 00:00:00", None), None);
            assert_eq!(read_exif_date("    :  :     :  :  ", None), None);
        }
    }

    /// Text that is no date, or a broken one.
    mod given_another_text {
        use super::*;

        #[test]
        fn when_it_is_read_then_there_is_no_date() {
            for text in [
                "",
                "D:",
                "D:2026",
                "D:ääääääää",
                "Table",
                "2026-12-27T10:03+",
            ] {
                assert_eq!(read_date(text), None, "for {text}");
            }
        }
    }
}
