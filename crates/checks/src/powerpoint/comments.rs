//! Finds comments on slides.

use std::collections::HashMap;

use super::Presentation;
use crate::error::CheckError;
use crate::office::Package;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Severity};
use crate::text::tidy;
use crate::xml::{Element, Visitor, XmlError};

/// Finds the comments on slides with their answers, and who wrote them.
pub struct Comments;

impl Check<Presentation> for Comments {
    fn id(&self) -> CheckId {
        CheckId::Comments
    }

    fn run(&self, presentation: &Presentation, findings: &mut Findings) -> Result<(), CheckError> {
        for slide in &presentation.slides {
            for comment in &slide.comments {
                if let Some(text) = tidy(&comment.text) {
                    findings.add(Finding::Comment {
                        text,
                        author: comment.author.as_deref().and_then(tidy),
                        severity: Severity::Medium,
                        place: slide.place(None),
                    });
                }
            }
        }
        Ok(())
    }
}

/// A comment or an answer to one.
pub struct Comment {
    /// Who wrote it, if the file says so.
    author: Option<String>,
    /// What it says.
    text: String,
}

/// Reads the comments of a slide from the part with this name. They only hold identifiers of `authors`.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_comments(
    package: &mut Package,
    part: &str,
    authors: &HashMap<String, String>,
) -> Result<Vec<Comment>, CheckError> {
    let mut reader = Reader {
        authors,
        comments: Vec::new(),
        open: Vec::new(),
        path: Vec::new(),
    };
    package.visit(part, &mut reader)?;
    Ok(reader.comments)
}

/// Reads comments. Old and new versions of PowerPoint write them in different ways.
struct Reader<'a> {
    /// The names of the authors by their identifiers.
    authors: &'a HashMap<String, String>,
    /// The comments so far, in the order in which they start.
    comments: Vec<Comment>,
    /// The indexes of the open comments. New ones have their answers inside, before their own text.
    open: Vec<usize>,
    /// The open elements.
    path: Vec<Step>,
}

/// An open element.
enum Step {
    /// A comment or an answer.
    Comment,
    /// A piece of text.
    Text,
    /// Something else.
    Other,
}

impl Reader<'_> {
    /// Adds text to the innermost open comment.
    fn push(&mut self, text: &str) {
        if let Some(&index) = self.open.last() {
            self.comments[index].text += text;
        }
    }
}

impl Visitor for Reader<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let step = match element.name().1 {
            "cm" | "reply" => {
                let id = element.attribute("authorId")?.unwrap_or_default();
                self.open.push(self.comments.len());
                self.comments.push(Comment {
                    author: self.authors.get(&id).cloned(),
                    text: String::new(),
                });
                Step::Comment
            }
            // The first is from new versions, the second from old ones
            "t" | "text" => Step::Text,
            "p" | "br" => {
                self.push("\n");
                Step::Other
            }
            _ => Step::Other,
        };
        self.path.push(step);
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if matches!(self.path.last(), Some(Step::Text)) {
            self.push(text);
        }
    }

    fn close(&mut self) {
        if matches!(self.path.pop(), Some(Step::Comment)) {
            self.open.pop();
        }
    }
}

/// Adds the names of those who wrote comments to `authors`, by their identifiers.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_authors(
    package: &mut Package,
    part: &str,
    authors: &mut HashMap<String, String>,
) -> Result<(), CheckError> {
    package.visit(part, &mut Authors { names: authors })
}

/// Reads the names of authors.
struct Authors<'a> {
    /// The names by their identifiers.
    names: &'a mut HashMap<String, String>,
}

impl Visitor for Authors<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        if matches!(element.name().1, "author" | "cmAuthor")
            && let (Some(id), Some(name)) = (element.attribute("id")?, element.attribute("name")?)
        {
            self.names.insert(id, name);
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}
