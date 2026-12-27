//! An open Word document.

use super::comments::{Comment, read_comments};
use super::paragraphs::{Paragraph, read_paragraphs};
use super::styles::Styles;
use crate::error::CheckError;
use crate::office::{Package, read_properties};
use crate::properties::HasProperties;
use crate::report::{Findings, Gap, PropertyName, TextPart};

/// A Word document with everything that the checks look at.
pub struct WordDocument {
    /// The paragraphs of all parts, with the main text first.
    pub paragraphs: Vec<Paragraph>,
    /// The comments.
    pub comments: Vec<Comment>,
    /// The names and values of the properties.
    properties: Vec<(PropertyName, String)>,
    /// Whether it holds images.
    has_images: bool,
    /// Whether it holds other files, such as the table behind a chart.
    has_embedded_files: bool,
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
            paragraphs.extend(read_paragraphs(
                package,
                &relationship.target,
                part,
                &styles,
            )?);
        }
        Ok(Self {
            paragraphs,
            comments,
            properties: read_properties(package)?,
            has_images: package.has_part_in("word/media/"),
            has_embedded_files: package.has_part_in("word/embeddings/"),
        })
    }

    /// Adds what no check looks at.
    pub fn add_gaps(&self, findings: &mut Findings) {
        if self.has_images {
            findings.add_gap(Gap::TextInImages);
        }
        if self.has_embedded_files {
            findings.add_gap(Gap::EmbeddedFiles);
        }
    }
}

impl HasProperties for WordDocument {
    fn properties(&self) -> &[(PropertyName, String)] {
        &self.properties
    }
}
