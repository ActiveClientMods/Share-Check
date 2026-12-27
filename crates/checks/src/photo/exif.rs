//! Reads the data that cameras write into photos.

use exif::{Context, Exif, In, Reader, Tag, Value};

use super::container::text;
use super::coordinates::{Coordinates, degrees};
use crate::date::read_exif_date;
use crate::report::{Gap, PropertyName};
use crate::text::tidy;

/// Texts and what they tell. The last ones are written by Windows in an encoding of its own.
const TEXTS: [(Tag, PropertyName); 14] = [
    (Tag::Artist, PropertyName::Author),
    (Tag::Copyright, PropertyName::Copyright),
    (Tag::ImageDescription, PropertyName::Description),
    (Tag::Software, PropertyName::Program),
    (Tag(Context::Tiff, 0x013C), PropertyName::Computer),
    (Tag::LensModel, PropertyName::Lens),
    (Tag::CameraOwnerName, PropertyName::CameraOwner),
    (Tag::BodySerialNumber, PropertyName::SerialNumber),
    (Tag::LensSerialNumber, PropertyName::SerialNumber),
    (Tag(Context::Tiff, 0x9C9B), PropertyName::Title),
    (Tag(Context::Tiff, 0x9C9C), PropertyName::Description),
    (Tag(Context::Tiff, 0x9C9D), PropertyName::Author),
    (Tag(Context::Tiff, 0x9C9E), PropertyName::Keywords),
    (Tag(Context::Tiff, 0x9C9F), PropertyName::Subject),
];

/// What the data of a camera tells.
#[derive(Default)]
pub struct CameraData {
    /// Where the photo was taken.
    pub coordinates: Option<Coordinates>,
    /// The names and values of the properties.
    pub properties: Vec<(PropertyName, String)>,
    /// What could not be read.
    pub gaps: Vec<Gap>,
}

/// Reads the data of a camera. What is damaged is left out and noted.
pub fn read_exif(data: Vec<u8>) -> CameraData {
    let mut result = CameraData::default();
    let exif = Reader::new()
        .continue_on_error(true)
        .read_raw(data)
        .or_else(|error| {
            result.gaps.push(Gap::UnreadableProperties);
            error.distill_partial_result(drop)
        });
    // The gap says that it could not be read
    let Ok(exif) = exif else {
        return result;
    };

    result.coordinates = coordinates(&exif);
    result.properties = properties(&exif);
    if value(&exif, Tag::MakerNote).is_some() {
        result.gaps.push(Gap::MakerNotes);
    }
    if exif
        .get_field(Tag::JPEGInterchangeFormat, In::THUMBNAIL)
        .is_some()
    {
        result.gaps.push(Gap::Preview);
    }
    result
}

/// Returns the value of a field about the picture itself.
fn value(exif: &Exif, tag: Tag) -> Option<&Value> {
    Some(&exif.get_field(tag, In::PRIMARY)?.value)
}

/// Returns the text of a field.
fn field_text(exif: &Exif, tag: Tag) -> Option<String> {
    match value(exif, tag)? {
        Value::Ascii(lines) => tidy(&text(lines.first()?)),
        // This is how Windows writes them
        Value::Byte(bytes) => tidy(&utf16(bytes, u16::from_le_bytes)),
        _ => None,
    }
}

/// Decodes a text with two bytes for each letter.
fn utf16(bytes: &[u8], from: fn([u8; 2]) -> u16) -> String {
    let units: Vec<u16> = bytes.as_chunks().0.iter().copied().map(from).collect();
    String::from_utf16_lossy(&units)
}

/// Returns where the photo was taken.
fn coordinates(exif: &Exif) -> Option<Coordinates> {
    let read = |tag, direction| match value(exif, tag)? {
        Value::Rational(parts) => {
            let direction = field_text(exif, direction)?.chars().next()?;
            Some(degrees(parts.iter().map(|part| part.to_f64()), direction))
        }
        _ => None,
    };
    Coordinates::new(
        read(Tag::GPSLatitude, Tag::GPSLatitudeRef)?,
        read(Tag::GPSLongitude, Tag::GPSLongitudeRef)?,
    )
}

/// Returns the names and values of what the photo tells.
fn properties(exif: &Exif) -> Vec<(PropertyName, String)> {
    let mut properties: Vec<(PropertyName, String)> = TEXTS
        .into_iter()
        .filter_map(|(tag, name)| Some((name, field_text(exif, tag)?)))
        .collect();
    properties.extend(camera(exif).map(|camera| (PropertyName::Camera, camera)));
    properties.extend(remark(exif).map(|remark| (PropertyName::Description, remark)));
    for (tag, zone, name) in [
        (
            Tag::DateTimeOriginal,
            Tag::OffsetTimeOriginal,
            PropertyName::Taken,
        ),
        (Tag::DateTime, Tag::OffsetTime, PropertyName::Changed),
    ] {
        let zone = field_text(exif, zone);
        let date = field_text(exif, tag).and_then(|date| read_exif_date(&date, zone.as_deref()));
        properties.extend(date.map(|date| (name, date)));
    }
    properties
}

/// Returns the name of the camera. Many write the name of their maker twice.
fn camera(exif: &Exif) -> Option<String> {
    let maker = field_text(exif, Tag::Make).unwrap_or_default();
    let model = field_text(exif, Tag::Model).unwrap_or_default();
    if model.to_lowercase().starts_with(&maker.to_lowercase()) {
        return tidy(&model);
    }
    tidy(&format!("{maker} {model}"))
}

/// Returns the remark of a user. Its first eight bytes tell the encoding.
fn remark(exif: &Exif) -> Option<String> {
    let (Value::Undefined(content, _) | Value::Byte(content)) = value(exif, Tag::UserComment)?
    else {
        return None;
    };
    let (encoding, content) = content.split_at_checked(8)?;
    let from = if exif.little_endian() {
        u16::from_le_bytes
    } else {
        u16::from_be_bytes
    };
    match encoding {
        b"ASCII\0\0\0" | b"\0\0\0\0\0\0\0\0" => tidy(&text(content)),
        b"UNICODE\0" => tidy(&utf16(content, from)),
        _ => None,
    }
}
