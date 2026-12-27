//! Reads the properties of an Office file. They are in up to three parts.

use super::Package;
use crate::date::read_date;
use crate::error::CheckError;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, PropertyName};
use crate::text::tidy;
use crate::xml::{Element, Visitor, XmlError};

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

/// Returns the names and values of all properties that tell something.
///
/// # Errors
///
/// Fails when one of the parts is damaged or unpacks to too much.
pub fn read_properties(package: &mut Package) -> Result<Vec<(PropertyName, String)>, CheckError> {
    let mut properties = Vec::new();
    for relationship in package.relationships("")? {
        let is_custom = match relationship.kind.as_str() {
            "core-properties" | "extended-properties" => false,
            "custom-properties" => true,
            _ => continue,
        };
        let mut reader = Fields::default();
        package.visit(&relationship.target, &mut reader)?;
        for (name, value) in reader.found {
            let Some(value) = tidy(&value) else {
                continue;
            };
            let name = if is_custom {
                tidy(&name).map(PropertyName::Custom)
            } else {
                known_name(&name, &value)
            };
            properties.extend(name.map(|name| (name, read_date(&value).unwrap_or(value))));
        }
    }
    properties.sort();
    properties.dedup();
    Ok(properties)
}

/// Returns what a property tells, or `None` for technical ones.
fn known_name(name: &str, value: &str) -> Option<PropertyName> {
    Some(match name {
        "creator" => PropertyName::Author,
        "lastModifiedBy" => PropertyName::LastEditor,
        "Company" => PropertyName::Company,
        "Manager" => PropertyName::Manager,
        "title" => PropertyName::Title,
        "subject" => PropertyName::Subject,
        "keywords" => PropertyName::Keywords,
        "description" => PropertyName::Description,
        "category" => PropertyName::Category,
        "Application" => PropertyName::Program,
        // Its name can tell about a customer, but almost every file has the usual one
        "Template" if !["Normal", "Normal.dotm", "Normal.dotx"].contains(&value) => {
            PropertyName::Template
        }
        "TotalTime" if value != "0" => PropertyName::EditingMinutes,
        "created" => PropertyName::Created,
        "modified" => PropertyName::Changed,
        "lastPrinted" => PropertyName::Printed,
        _ => return None,
    })
}

/// Reads the fields of a part. Each is an element right below the outermost one.
#[derive(Default)]
struct Fields {
    /// How many elements are open.
    depth: usize,
    /// The names and values so far.
    found: Vec<(String, String)>,
}

impl Visitor for Fields {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        self.depth += 1;
        if self.depth == 2 {
            // Those made by users have their name in an attribute
            let name = element.attribute("name")?;
            let name = name.unwrap_or_else(|| element.name().1.to_owned());
            self.found.push((name, String::new()));
        }
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.depth >= 2
            && let Some((_, value)) = self.found.last_mut()
        {
            value.push_str(text);
        }
    }

    fn close(&mut self) {
        self.depth -= 1;
    }
}
