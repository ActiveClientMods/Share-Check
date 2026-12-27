//! An open PowerPoint presentation.

use std::collections::{BTreeSet, HashMap};

use super::comments::{Comment, read_authors, read_comments};
use super::slide_content::{SlideContent, read_content};
use crate::error::CheckError;
use crate::office::{Package, Relationship, read_properties};
use crate::properties::HasProperties;
use crate::report::{Findings, Gap, Place, PropertyName};
use crate::xml::{Element, Visitor, XmlError};

/// A presentation with everything that the checks look at.
pub struct Presentation {
    /// The slides, in the order of the show.
    pub slides: Vec<Slide>,
    /// Where the images and files inside are shown, by the names of their parts.
    pub holders: HashMap<String, Place>,
    /// The names and values of the properties.
    properties: Vec<(PropertyName, String)>,
    /// What it holds that no check looks at.
    gaps: Vec<Gap>,
}

/// A slide.
pub struct Slide {
    /// Its number, starting at 1.
    number: u32,
    /// What is on it.
    pub content: SlideContent,
    /// What the speaker wrote below it.
    pub notes: String,
    /// The comments on it.
    pub comments: Vec<Comment>,
    /// The places of other files that it leads to.
    pub linked_files: BTreeSet<String>,
}

impl Slide {
    /// Returns the place of an object with this name on the slide, or of the whole slide.
    pub fn place(&self, object: Option<String>) -> Place {
        Place::Slide {
            number: self.number,
            title: self.content.title.clone(),
            object,
        }
    }
}

impl Presentation {
    /// Reads the presentation in `package`, whose list of slides is in the part `main`.
    ///
    /// # Errors
    ///
    /// Fails when a part is damaged or the file unpacks to too much.
    pub fn read(package: &mut Package, main: &str) -> Result<Self, CheckError> {
        let mut list = SlideList::default();
        package.visit(main, &mut list)?;
        let relationships = package.relationships(main)?;
        let mut authors = HashMap::new();
        for relationship in &relationships {
            if matches!(relationship.kind.as_str(), "commentAuthors" | "authors") {
                read_authors(package, &relationship.target, &mut authors)?;
            }
        }

        let mut slides = Vec::new();
        let mut holders = HashMap::new();
        for (number, id) in (1..).zip(list.ids) {
            if let Some(target) = relationships.iter().find(|part| part.id == id) {
                let content = read_content(package, &target.target, list.slide_size)?;
                let mut slide = Slide {
                    number,
                    content,
                    notes: String::new(),
                    comments: Vec::new(),
                    linked_files: BTreeSet::new(),
                };
                for part in package.relationships(&target.target)? {
                    slide.add_part(package, part, &authors)?;
                }
                for file in package.files_behind(&target.target)? {
                    holders.entry(file).or_insert_with(|| slide.place(None));
                }
                slides.push(slide);
            }
        }
        Ok(Self {
            slides,
            holders,
            properties: read_properties(package)?,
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

impl HasProperties for Presentation {
    fn properties(&self) -> &[(PropertyName, String)] {
        &self.properties
    }
}

impl Slide {
    /// Adds what matters of something that the slide leads to.
    ///
    /// # Errors
    ///
    /// Fails when a part is damaged or unpacks to too much.
    fn add_part(
        &mut self,
        package: &mut Package,
        part: Relationship,
        authors: &HashMap<String, String>,
    ) -> Result<(), CheckError> {
        match part.kind.as_str() {
            _ if part.leads_to_file() => {
                self.linked_files.insert(part.target);
            }
            "comments" => self
                .comments
                .extend(read_comments(package, &part.target, authors)?),
            // The numbers of a chart can be in another file
            "notesSlide" | "chart" => {
                if part.kind == "notesSlide" {
                    self.notes += &read_content(package, &part.target, None)?.text;
                }
                let links = package.relationships(&part.target)?.into_iter();
                self.linked_files.extend(
                    links
                        .filter(Relationship::leads_to_file)
                        .map(|link| link.target),
                );
            }
            _ => {}
        }
        Ok(())
    }
}

/// Returns what is in the file that no check looks at.
fn gaps(package: &Package) -> Vec<Gap> {
    [
        ("ppt/media/", Gap::TextInImages),
        ("docProps/thumbnail", Gap::Preview),
    ]
    .into_iter()
    .filter(|(part, _)| package.has_part_in(part))
    .map(|(_, gap)| gap)
    .collect()
}

/// Reads the list of slides.
#[derive(Default)]
struct SlideList {
    /// What refers to the parts with the slides, in the order of the show.
    ids: Vec<String>,
    /// The width and height of all slides, if the file says so.
    slide_size: Option<(f64, f64)>,
}

impl Visitor for SlideList {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        match element.name().1 {
            "sldId" => {
                // It also has a number that is called the same, but without a namespace
                let id = element
                    .attributes()?
                    .into_iter()
                    .find(|attribute| attribute.name == "id" && !attribute.namespace.is_empty());
                self.ids
                    .push(id.map(|attribute| attribute.value).unwrap_or_default());
            }
            "sldSz" => {
                let number = |name| {
                    Ok::<_, XmlError>(element.attribute(name)?.and_then(|text| text.parse().ok()))
                };
                self.slide_size = number("cx")?.zip(number("cy")?);
            }
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}
