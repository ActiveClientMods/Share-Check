//! Finds comments in Word documents.

use std::collections::HashMap;

use super::paragraphs::Paragraph;
use super::{WordDocument, is_word};
use crate::error::CheckError;
use crate::office::Package;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};
use crate::text::tidy;
use crate::xml::{Element, Visitor, XmlError};

/// Finds the comments and who wrote them, also those that are marked as done.
pub struct Comments;

impl Check<WordDocument> for Comments {
    fn id(&self) -> CheckId {
        CheckId::Comments
    }

    fn run(&self, document: &WordDocument, findings: &mut Findings) -> Result<(), CheckError> {
        let mut places: HashMap<&str, &Paragraph> = HashMap::new();
        for paragraph in &document.paragraphs {
            for id in &paragraph.comments {
                places.entry(id).or_insert(paragraph);
            }
        }
        for comment in &document.comments {
            let Some(text) = tidy(&comment.text) else {
                continue;
            };
            let place = places
                .get(comment.id.as_str())
                .map_or(Place::Document, |paragraph| paragraph.place());
            findings.add(Finding::Comment {
                text,
                author: comment.author.as_deref().and_then(tidy),
                severity: Severity::Medium,
                place,
            });
        }
        Ok(())
    }
}

/// A comment.
pub struct Comment {
    /// The text refers to it by this.
    id: String,
    /// Who wrote it, if the file says so.
    author: Option<String>,
    /// What it says.
    text: String,
}

/// Reads the comments in the part with this name.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_comments(package: &mut Package, name: &str) -> Result<Vec<Comment>, CheckError> {
    let mut reader = Reader::default();
    package.visit(name, &mut reader)?;
    Ok(reader.comments)
}

/// Reads comments.
#[derive(Default)]
struct Reader {
    /// The comments so far.
    comments: Vec<Comment>,
    /// Whether what comes next is text of a comment.
    is_text: bool,
}

impl Visitor for Reader {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (namespace, name) = element.name();
        self.is_text = is_word(namespace) && name == "t";
        if !is_word(namespace) {
            return Ok(());
        }
        match name {
            "comment" => self.comments.push(Comment {
                id: element.attribute("id")?.unwrap_or_default(),
                author: element.attribute("author")?,
                text: String::new(),
            }),
            "p" | "br" => self.add("\n"),
            "tab" => self.add(" "),
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.is_text {
            self.add(text);
        }
    }

    fn close(&mut self) {
        self.is_text = false;
    }
}

impl Reader {
    /// Adds text to the last comment.
    fn add(&mut self, text: &str) {
        if let Some(comment) = self.comments.last_mut() {
            comment.text.push_str(text);
        }
    }
}
