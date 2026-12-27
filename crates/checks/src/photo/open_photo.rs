//! An open photo.

use super::container::{PNG_START, Parts, read_jpeg, read_png};
use super::coordinates::{Coordinates, read_xmp_degrees};
use super::exif::read_exif;
use super::heif::{is_heif, read_heif};
use crate::error::CheckError;
use crate::properties::{HasProperties, from_xmp};
use crate::report::{Findings, Gap, PropertyName};
use crate::text::tidy;
use crate::xmp::{XmpProperty, read_xmp};

/// The namespace that XMP uses for the data of cameras.
const EXIF: &str = "http://ns.adobe.com/exif/1.0/";

/// A photo or another image, with everything that the checks look at.
pub struct Photo {
    /// Where it was taken.
    pub coordinates: Option<Coordinates>,
    /// The names and values of the properties.
    properties: Vec<(PropertyName, String)>,
    /// What no check looks at.
    gaps: Vec<Gap>,
}

impl Photo {
    /// Reads a photo from the content of its file.
    ///
    /// # Errors
    ///
    /// Fails when the file ends too early.
    pub fn read(content: &[u8]) -> Result<Self, CheckError> {
        let parts = if content.starts_with(PNG_START) {
            read_png(content)
        } else if is_heif(content) {
            read_heif(content)
        } else {
            read_jpeg(content)
        };
        let Parts {
            exif,
            xmp,
            texts,
            mut gaps,
        } = parts.map_err(|cause| CheckError::Damaged(cause.into()))?;

        let mut coordinates = None;
        let mut properties: Vec<(PropertyName, String)> =
            texts.into_iter().filter_map(from_text).collect();
        for data in exif {
            let data = read_exif(data);
            coordinates = coordinates.or(data.coordinates);
            properties.extend(data.properties);
            gaps.extend(data.gaps);
        }
        for packet in xmp {
            let mut entries = Vec::new();
            if read_xmp(&packet, &mut entries).is_err() {
                gaps.push(Gap::UnreadableProperties);
            }
            coordinates = coordinates.or_else(|| xmp_coordinates(&entries));
            let known = properties.clone();
            properties.extend(
                entries
                    .into_iter()
                    .filter_map(from_xmp)
                    .filter(|(name, _)| !is_known(&known, name)),
            );
        }
        properties.sort();
        properties.dedup();
        Ok(Self {
            coordinates,
            properties,
            gaps,
        })
    }

    /// Adds what no check looks at.
    pub fn add_gaps(&self, findings: &mut Findings) {
        for gap in &self.gaps {
            findings.add_gap(*gap);
        }
    }
}

impl HasProperties for Photo {
    fn properties(&self) -> &[(PropertyName, String)] {
        &self.properties
    }
}

/// Returns whether the camera already told this in its own words, such as a date without a time zone.
fn is_known(known: &[(PropertyName, String)], name: &PropertyName) -> bool {
    let has_one_value = matches!(
        name,
        PropertyName::Camera | PropertyName::Lens | PropertyName::Taken | PropertyName::Changed
    );
    has_one_value && known.iter().any(|(known, _)| known == name)
}

/// Returns where a photo was taken from its properties in XMP.
fn xmp_coordinates(entries: &[XmpProperty]) -> Option<Coordinates> {
    let read = |name| {
        let mut entries = entries.iter();
        let entry = entries.find(|entry| entry.namespace == EXIF && entry.name == name)?;
        read_xmp_degrees(&entry.value)
    };
    Coordinates::new(read("GPSLatitude")?, read("GPSLongitude")?)
}

/// Returns what a text in an image file tells.
fn from_text((name, value): (String, String)) -> Option<(PropertyName, String)> {
    let name = match name.as_str() {
        "" | "Comment" | "Description" => PropertyName::Description,
        "Title" => PropertyName::Title,
        "Author" => PropertyName::Author,
        "Copyright" => PropertyName::Copyright,
        "Software" => PropertyName::Program,
        "Source" => PropertyName::Camera,
        "Creation Time" => PropertyName::Created,
        name => PropertyName::Custom(tidy(name)?),
    };
    Some((name, tidy(&value)?))
}
