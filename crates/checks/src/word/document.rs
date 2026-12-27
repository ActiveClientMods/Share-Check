//! An open Word document.

use std::collections::HashMap;

use super::comments::{Comment, read_comments};
use super::paragraphs::{Paragraph, read_paragraphs};
use super::styles::Styles;
use crate::error::CheckError;
use crate::office::{Package, read_properties};
use crate::properties::HasProperties;
use crate::report::{Findings, Gap, Place, PropertyName, TextPart};

/// A Word document with everything that the checks look at.
pub struct WordDocument {
    /// The paragraphs of all parts, with the main text first.
    pub paragraphs: Vec<Paragraph>,
    /// The comments.
    pub comments: Vec<Comment>,
    /// Where the images and files inside are shown, by the names of their parts.
    pub holders: HashMap<String, Place>,
    /// The names and values of the properties.
    properties: Vec<(PropertyName, String)>,
    /// Whether it holds images.
    has_images: bool,
}

impl WordDocument {
    /// Reads the document in `package`, whose main text is in the part `main`.
    ///
    /// # Errors
    ///
    /// Fails when a part is damaged or the file unpacks to too much.
    pub fn read(package: &mut Package, main: &str) -> Result<Self, CheckError> {
        let relationships = package.relationships(main)?;
        let mut styles = Styles::default();
        if let Some(part) = relationships.iter().find(|part| part.kind == "styles") {
            package.visit(&part.target, &mut styles)?;
        }

        let mut paragraphs = read_paragraphs(package, main, TextPart::Body, &styles)?;
        let mut holders = HashMap::new();
        add_holders(package, main, &paragraphs, &mut holders)?;
        let mut comments = Vec::new();
        for relationship in relationships.iter().filter(|part| !part.is_external) {
            let part = match relationship.kind.as_str() {
                "header" => TextPart::Header,
                "footer" => TextPart::Footer,
                "footnotes" => TextPart::Footnotes,
                "endnotes" => TextPart::Endnotes,
                "comments" => {
                    comments.extend(read_comments(package, &relationship.target)?);
                    continue;
                }
                _ => continue,
            };
            let of_part = read_paragraphs(package, &relationship.target, part, &styles)?;
            add_holders(package, &relationship.target, &of_part, &mut holders)?;
            paragraphs.extend(of_part);
        }
        Ok(Self {
            paragraphs,
            comments,
            holders,
            properties: read_properties(package)?,
            has_images: package.has_part_in("word/media/"),
        })
    }

    /// Adds what no check looks at.
    pub fn add_gaps(&self, findings: &mut Findings) {
        if self.has_images {
            findings.add_gap(Gap::TextInImages);
        }
    }
}

/// Adds which of the `paragraphs` of a part show which images and files.
///
/// # Errors
///
/// Fails when a list of what a part leads to is damaged or unpacks to too much.
fn add_holders(
    package: &mut Package,
    part: &str,
    paragraphs: &[Paragraph],
    holders: &mut HashMap<String, Place>,
) -> Result<(), CheckError> {
    let targets: HashMap<String, String> = package
        .relationships(part)?
        .into_iter()
        .filter(|relationship| !relationship.is_external)
        .map(|relationship| (relationship.id, relationship.target))
        .collect();
    for paragraph in paragraphs {
        for target in paragraph.objects.iter().filter_map(|id| targets.get(id)) {
            for file in package.files_behind(target)? {
                holders.entry(file).or_insert_with(|| paragraph.place());
            }
        }
    }
    Ok(())
}

impl HasProperties for WordDocument {
    fn properties(&self) -> &[(PropertyName, String)] {
        &self.properties
    }
}
