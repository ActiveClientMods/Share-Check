//! An open Excel workbook.

use std::collections::{BTreeSet, HashMap};

use super::comments::{Comment, SheetComments, read_people};
use super::shared_strings::read_shared_strings;
use super::sheet::{Cells, read_cells};
use crate::error::CheckError;
use crate::office::{Package, read_properties};
use crate::properties::HasProperties;
use crate::report::{Findings, Gap, Place, PropertyName};
use crate::text::tidy;
use crate::xml::{Element, Visitor, XmlError};

/// A workbook with everything that the checks look at.
pub struct Workbook {
    /// The sheets, in the order of their tabs.
    pub sheets: Vec<Sheet>,
    /// The places of other files that it links to.
    pub linked_files: BTreeSet<String>,
    /// Where the images and files inside are shown, by the names of their parts.
    pub holders: HashMap<String, Place>,
    /// The names and values of the properties.
    properties: Vec<(PropertyName, String)>,
    /// What it holds that no check looks at.
    gaps: Vec<Gap>,
}

/// A sheet.
pub struct Sheet {
    /// Its name.
    pub name: String,
    /// Whether people see it.
    pub visibility: Visibility,
    /// What matters of its cells.
    pub cells: Cells,
    /// The comments on its cells.
    pub comments: Vec<Comment>,
}

/// Whether people see a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Excel shows it.
    Visible,
    /// Excel lists it when someone wants to see hidden sheets.
    Hidden,
    /// Only programs find it.
    VeryHidden,
}

impl Workbook {
    /// Reads the workbook in `package`, whose list of sheets is in the part `main`.
    ///
    /// # Errors
    ///
    /// Fails when a part is damaged or the file unpacks to too much.
    pub fn read(package: &mut Package, main: &str) -> Result<Self, CheckError> {
        let mut list = SheetList::default();
        package.visit(main, &mut list)?;
        let relationships = package.relationships(main)?;
        let part = |kind| {
            relationships
                .iter()
                .find(|part| part.kind == kind)
                .map(|part| part.target.as_str())
        };
        let shared_strings = match part("sharedStrings") {
            Some(part) => read_shared_strings(package, part)?,
            None => Vec::new(),
        };
        let people = match part("person") {
            Some(part) => read_people(package, part)?,
            None => Default::default(),
        };

        let mut linked_files = BTreeSet::new();
        for relationship in &relationships {
            if relationship.kind == "externalLink" {
                let targets = package.relationships(&relationship.target)?.into_iter();
                // One file can have a short and a full path
                linked_files.extend(
                    targets
                        .filter(|part| part.is_external)
                        .map(|part| part.target)
                        .max_by_key(String::len),
                );
            }
        }

        let mut sheets = Vec::new();
        let mut holders = HashMap::new();
        for entry in list.sheets {
            let target = relationships.iter().find(|part| part.id == entry.id);
            let Some(target) = target.map(|part| part.target.as_str()) else {
                continue;
            };
            let mut comments = SheetComments::default();
            for relationship in package.relationships(target)? {
                match relationship.kind.as_str() {
                    "comments" | "threadedComment" => {
                        package.visit(&relationship.target, &mut comments)?;
                    }
                    "hyperlink" if relationship.leads_to_file() => {
                        linked_files.insert(relationship.target);
                    }
                    _ => {}
                }
            }
            for file in package.files_behind(target)? {
                holders.entry(file).or_insert_with(|| Place::Sheet {
                    name: entry.name.clone(),
                    cells: None,
                });
            }
            sheets.push(Sheet {
                cells: read_cells(package, target, &shared_strings)?,
                comments: comments.finish(&people),
                name: entry.name,
                visibility: entry.visibility,
            });
        }

        let mut properties = read_properties(package)?;
        properties.extend(
            list.folder
                .as_deref()
                .and_then(tidy)
                .map(|folder| (PropertyName::Folder, folder)),
        );
        properties.sort();
        Ok(Self {
            sheets,
            linked_files,
            holders,
            properties,
            gaps: gaps(package),
        })
    }

    /// Adds what no check looks at.
    pub fn add_gaps(&self, findings: &mut Findings) {
        for gap in &self.gaps {
            findings.add_gap(*gap);
        }
    }
}

impl HasProperties for Workbook {
    fn properties(&self) -> &[(PropertyName, String)] {
        &self.properties
    }
}

/// Returns what is in the file that no check looks at.
fn gaps(package: &Package) -> Vec<Gap> {
    [
        ("xl/media/", Gap::TextInImages),
        ("xl/pivotCache/", Gap::PivotData),
        ("xl/connections.xml", Gap::DataConnections),
    ]
    .into_iter()
    .filter(|(part, _)| package.has_part_in(part))
    .map(|(_, gap)| gap)
    .collect()
}

/// A sheet as the list of sheets names it.
struct Entry {
    /// Its name.
    name: String,
    /// Refers to the part with its cells.
    id: String,
    /// Whether people see it.
    visibility: Visibility,
}

/// Reads the list of sheets.
#[derive(Default)]
struct SheetList {
    /// The sheets so far.
    sheets: Vec<Entry>,
    /// The folder in which the file was saved, if it says so.
    folder: Option<String>,
}

impl Visitor for SheetList {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        match element.name().1 {
            "sheet" => self.sheets.push(Entry {
                name: element.attribute("name")?.unwrap_or_default(),
                id: element.attribute("id")?.unwrap_or_default(),
                visibility: match element.attribute("state")?.as_deref() {
                    Some("hidden") => Visibility::Hidden,
                    Some("veryHidden") => Visibility::VeryHidden,
                    _ => Visibility::Visible,
                },
            }),
            "absPath" => self.folder = element.attribute("url")?,
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}
