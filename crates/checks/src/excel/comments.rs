//! Finds comments on cells.

use std::collections::{HashMap, HashSet};

use super::Workbook;
use crate::error::CheckError;
use crate::office::Package;
use crate::registry::{Check, CheckId};
use crate::report::{Finding, Findings, Place, Severity};
use crate::text::tidy;
use crate::xml::{Element, Visitor, XmlError};

/// Finds the comments and notes on cells, and who wrote them.
pub struct Comments;

impl Check<Workbook> for Comments {
    fn id(&self) -> CheckId {
        CheckId::Comments
    }

    fn run(&self, workbook: &Workbook, findings: &mut Findings) -> Result<(), CheckError> {
        for sheet in &workbook.sheets {
            for comment in &sheet.comments {
                let Some(text) = tidy(&comment.text) else {
                    continue;
                };
                findings.add(Finding::Comment {
                    text,
                    author: comment.author.as_deref().and_then(tidy),
                    severity: Severity::Medium,
                    place: Place::Sheet {
                        name: sheet.name.clone(),
                        cells: Some(comment.cell.clone()),
                    },
                });
            }
        }
        Ok(())
    }
}

/// A comment on a cell.
pub struct Comment {
    /// The name of the cell, such as `B4`.
    cell: String,
    /// Who wrote it. In newer comments it is first an identifier.
    author: Option<String>,
    /// What it says.
    text: String,
}

/// The comments of one sheet. Excel calls the older ones notes.
#[derive(Default)]
pub struct SheetComments {
    /// The names of those who wrote notes.
    authors: Vec<String>,
    /// The older ones.
    notes: Vec<Comment>,
    /// The newer ones, with answers.
    threads: Vec<Comment>,
    /// Whether the last comment is one of the newer ones.
    is_thread: bool,
    /// Whether what comes next is the name of an author.
    is_author: bool,
    /// Whether what comes next is part of a comment.
    is_text: bool,
}

impl SheetComments {
    /// Returns all comments with the names of `people`, who are known by their identifiers.
    ///
    /// For each newer comment there is also a note that tells users of old versions to get a new one.
    pub fn finish(mut self, people: &HashMap<String, String>) -> Vec<Comment> {
        for comment in &mut self.threads {
            comment.author = comment
                .author
                .as_ref()
                .and_then(|id| people.get(id))
                .cloned();
        }
        let cells: HashSet<String> = self
            .threads
            .iter()
            .map(|comment| comment.cell.clone())
            .collect();
        self.notes.retain(|note| !cells.contains(&note.cell));
        self.notes.extend(self.threads);
        self.notes
    }
}

impl Visitor for SheetComments {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (_, name) = element.name();
        (self.is_author, self.is_text) = (false, false);
        match name {
            "author" => {
                self.authors.push(String::new());
                self.is_author = true;
            }
            "comment" => {
                self.is_thread = false;
                let author = element
                    .attribute("authorId")?
                    .and_then(|id| self.authors.get(id.parse::<usize>().ok()?).cloned());
                self.notes.push(Comment {
                    cell: element.attribute("ref")?.unwrap_or_default(),
                    author,
                    text: String::new(),
                });
            }
            "threadedComment" => {
                self.is_thread = true;
                self.threads.push(Comment {
                    cell: element.attribute("ref")?.unwrap_or_default(),
                    author: element.attribute("personId")?,
                    text: String::new(),
                });
            }
            "t" => self.is_text = !self.is_thread,
            "text" => self.is_text = self.is_thread,
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.is_author
            && let Some(author) = self.authors.last_mut()
        {
            author.push_str(text);
        }
        let comments = if self.is_thread {
            &mut self.threads
        } else {
            &mut self.notes
        };
        if self.is_text
            && let Some(comment) = comments.last_mut()
        {
            comment.text.push_str(text);
        }
    }

    fn close(&mut self) {
        (self.is_author, self.is_text) = (false, false);
    }
}

/// Returns the names of people by their identifiers from the part with this name.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_people(
    package: &mut Package,
    name: &str,
) -> Result<HashMap<String, String>, CheckError> {
    let mut people = People::default();
    package.visit(name, &mut people)?;
    Ok(people.names)
}

/// Reads the names of people.
#[derive(Default)]
struct People {
    /// The names by their identifiers.
    names: HashMap<String, String>,
}

impl Visitor for People {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        if element.name().1 == "person"
            && let (Some(id), Some(name)) =
                (element.attribute("id")?, element.attribute("displayName")?)
        {
            self.names.insert(id, name);
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}
