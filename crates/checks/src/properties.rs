//! What files tell about themselves, whatever their kind.

use crate::date::read_date;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, PropertyName};
use crate::text::tidy;
use crate::xmp::XmpProperty;

/// The namespace that XMP uses for properties PDF programs or their users made up.
const CUSTOM: &str = "http://ns.adobe.com/pdfx/1.3/";

/// An open file with properties.
pub trait HasProperties {
    /// Returns the names and values of the properties.
    fn properties(&self) -> &[(PropertyName, String)];
}

/// Finds who made the file, for which company, with what and when.
pub struct Properties;

impl<D: HasProperties> Check<D> for Properties {
    fn id(&self) -> CheckId {
        CheckId::Properties
    }

    fn run(&self, document: &D, findings: &mut Findings) -> Result<(), CheckError> {
        for (name, value) in document.properties() {
            findings.add(Finding::Property {
                severity: name.severity(),
                name: name.clone(),
                value: value.clone(),
                place: Place::Document,
            });
        }
        Ok(())
    }
}

/// Returns the name and the value of a property in XMP, or `None` for technical ones.
pub fn from_xmp(property: XmpProperty) -> Option<(PropertyName, String)> {
    let name = match (property.namespace.as_str(), property.name.as_str()) {
        ("http://purl.org/dc/elements/1.1/", "title") => PropertyName::Title,
        ("http://purl.org/dc/elements/1.1/", "creator") => PropertyName::Author,
        ("http://purl.org/dc/elements/1.1/", "description") => PropertyName::Subject,
        ("http://purl.org/dc/elements/1.1/", "subject")
        | ("http://ns.adobe.com/pdf/1.3/", "Keywords") => PropertyName::Keywords,
        ("http://ns.adobe.com/pdf/1.3/", "Producer")
        | ("http://ns.adobe.com/xap/1.0/", "CreatorTool") => PropertyName::Program,
        ("http://ns.adobe.com/xap/1.0/", "CreateDate") => PropertyName::Created,
        ("http://ns.adobe.com/xap/1.0/", "ModifyDate") => PropertyName::Changed,
        ("http://purl.org/dc/elements/1.1/", "rights") => PropertyName::Copyright,
        ("http://ns.adobe.com/tiff/1.0/", "Model") => PropertyName::Camera,
        ("http://ns.adobe.com/exif/1.0/", "DateTimeOriginal")
        | ("http://ns.adobe.com/photoshop/1.0/", "DateCreated") => PropertyName::Taken,
        ("http://ns.adobe.com/exif/1.0/aux/", "SerialNumber" | "LensSerialNumber")
        | ("http://cipa.jp/exif/1.0/", "BodySerialNumber" | "LensSerialNumber") => {
            PropertyName::SerialNumber
        }
        ("http://ns.adobe.com/exif/1.0/aux/", "OwnerName")
        | ("http://cipa.jp/exif/1.0/", "CameraOwnerName") => PropertyName::CameraOwner,
        ("http://ns.adobe.com/photoshop/1.0/", "City" | "State" | "Country")
        | ("http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/", "Location") => PropertyName::PlaceName,
        (CUSTOM, name) => custom_name(name)?,
        _ => return None,
    };
    Some((name, readable(tidy(&property.value)?)))
}

/// Returns the name of a property that isn't in the standard. Office programs write some of them.
pub fn custom_name(name: &str) -> Option<PropertyName> {
    Some(match name {
        "Company" => PropertyName::Company,
        "Manager" => PropertyName::Manager,
        name => PropertyName::Custom(tidy(name)?),
    })
}

/// Returns a date the way the window shows it, and any other text as it is.
pub fn readable(value: String) -> String {
    read_date(&value).unwrap_or(value)
}
