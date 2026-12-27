//! Reads the text of a Word document.

use std::rc::Rc;

use super::is_word;
use super::styles::{Styles, is_heading_level, is_on};
use crate::error::CheckError;
use crate::office::Package;
use crate::report::{ChangeKind, Place, TextPart};
use crate::text::{excerpt, tidy};
use crate::xml::{Element, Visitor, XmlError};

/// A paragraph.
pub struct Paragraph {
    /// The part of the document it is in.
    part: TextPart,
    /// Its number in this part, starting at 1.
    number: u32,
    /// The heading above it.
    heading: Option<Rc<str>>,
    /// Its text. Neighbours always differ in more than their text.
    pub pieces: Vec<Piece>,
    /// The identifiers of the comments on it.
    pub comments: Vec<String>,
    /// What refers to the images, charts and files in it.
    pub objects: Vec<String>,
    /// Its style.
    style: Option<String>,
    /// Whether it is a heading, if it says so itself.
    is_heading: Option<bool>,
}

/// Text that has one state.
pub struct Piece {
    /// The text.
    pub text: String,
    /// Whether Word hides it.
    pub is_hidden: bool,
    /// The tracked change it belongs to.
    pub change: Option<Rc<Change>>,
}

/// A tracked change.
#[derive(PartialEq, Eq)]
pub struct Change {
    /// What was done.
    pub kind: ChangeKind,
    /// Who did it, if the file says so.
    pub author: Option<String>,
}

impl Paragraph {
    /// Returns where the paragraph is.
    pub fn place(&self) -> Place {
        Place::Paragraph {
            part: self.part,
            number: self.number,
            heading: self.heading.as_deref().map(str::to_owned),
            excerpt: excerpt(&self.visible_text()),
        }
    }

    /// Returns what people see who read the document.
    fn visible_text(&self) -> String {
        self.pieces
            .iter()
            .filter(|piece| {
                let is_gone = |change: &Rc<Change>| change.kind == ChangeKind::Deleted;
                !piece.is_hidden && !piece.change.as_ref().is_some_and(is_gone)
            })
            .map(|piece| piece.text.as_str())
            .collect()
    }

    /// Adds text at the end.
    fn push(&mut self, text: &str, is_hidden: bool, change: Option<&Rc<Change>>) {
        match self.pieces.last_mut() {
            Some(last) if last.is_hidden == is_hidden && last.change.as_ref() == change => {
                last.text.push_str(text);
            }
            _ => self.pieces.push(Piece {
                text: text.to_owned(),
                is_hidden,
                change: change.cloned(),
            }),
        }
    }
}

/// Reads all paragraphs in one part of a document.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_paragraphs(
    package: &mut Package,
    name: &str,
    part: TextPart,
    styles: &Styles,
) -> Result<Vec<Paragraph>, CheckError> {
    let mut reader = Reader {
        part,
        styles,
        paragraphs: Vec::new(),
        count: 0,
        path: Vec::new(),
        open: Vec::new(),
        runs: Vec::new(),
        changes: Vec::new(),
        skipped: 0,
    };
    package.visit(name, &mut reader)?;

    let mut paragraphs = reader.paragraphs;
    let mut heading: Option<Rc<str>> = None;
    for paragraph in &mut paragraphs {
        paragraph.heading.clone_from(&heading);
        let is_heading = paragraph.is_heading.unwrap_or_else(|| {
            styles
                .paragraph(paragraph.style.as_deref())
                .is_some_and(|style| styles.is_heading(style))
        });
        if is_heading && let Some(text) = excerpt(&paragraph.visible_text()) {
            heading = Some(text.into());
        }
    }
    Ok(paragraphs)
}

/// What has to be undone when an element ends.
enum Step {
    /// A paragraph ends.
    Paragraph,
    /// A run ends, which is text with one look.
    Run,
    /// A tracked change ends.
    Change,
    /// The text itself ends.
    Text,
    /// Nothing.
    Other,
}

/// How the text of a run looks, as far as it matters.
#[derive(Default)]
struct Run {
    /// Its style.
    style: Option<String>,
    /// Whether it is hidden, if it says so itself.
    is_hidden: Option<bool>,
    /// Whether what comes next is its text.
    is_text: bool,
}

/// Reads paragraphs. A text box puts whole paragraphs inside a run, so there can be several open ones.
struct Reader<'a> {
    /// The part of the document.
    part: TextPart,
    /// The styles of the document.
    styles: &'a Styles,
    /// All paragraphs so far, in the order in which they start.
    paragraphs: Vec<Paragraph>,
    /// How many paragraphs there were that are not in a text box.
    count: u32,
    /// The open elements.
    path: Vec<Step>,
    /// The indexes of the open paragraphs.
    open: Vec<usize>,
    /// The open runs.
    runs: Vec<Run>,
    /// The open tracked changes.
    changes: Vec<Rc<Change>>,
    /// How many elements are open that are not read.
    skipped: usize,
}

impl Reader<'_> {
    /// Returns the innermost open paragraph.
    fn paragraph(&mut self) -> Option<&mut Paragraph> {
        self.paragraphs.get_mut(*self.open.last()?)
    }

    /// Adds text to the open paragraph, with the look of the open run.
    fn push(&mut self, text: &str) {
        let (Some(run), Some(&index)) = (self.runs.last(), self.open.last()) else {
            return;
        };
        let paragraph = &mut self.paragraphs[index];
        let is_hidden = run.is_hidden.unwrap_or_else(|| {
            let of_paragraph = self.styles.paragraph(paragraph.style.as_deref());
            [run.style.as_deref(), of_paragraph]
                .into_iter()
                .flatten()
                .any(|style| self.styles.is_hidden(style))
        });
        paragraph.push(text, is_hidden, self.changes.last());
    }

    /// Starts a tracked change.
    ///
    /// # Errors
    ///
    /// Fails when its attributes are damaged.
    fn start_change(&mut self, element: &Element<'_>, kind: ChangeKind) -> Result<Step, XmlError> {
        let author = element.attribute("author")?;
        self.changes.push(Rc::new(Change {
            kind,
            author: author.as_deref().and_then(tidy),
        }));
        Ok(Step::Change)
    }
}

impl Visitor for Reader<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (namespace, name) = element.name();
        // A copy for old programs, the old place of moved text, how something looked before a change, and
        // lines that Word draws itself
        let is_skipped = matches!(name, "Fallback" | "moveFrom")
            || name.ends_with("PrChange")
            || matches!(name, "footnote" | "endnote") && element.attribute("type")?.is_some();
        if self.skipped > 0 || is_skipped {
            self.skipped += 1;
            return Ok(());
        }
        if !is_word(namespace) {
            // Images of new and old versions, files and charts
            let id = match name {
                "blip" => element.attribute("embed")?,
                "imagedata" | "OLEObject" | "chart" => element.attribute("id")?,
                _ => None,
            };
            if let Some(paragraph) = self.paragraph() {
                paragraph.objects.extend(id);
            }
            self.path.push(Step::Other);
            return Ok(());
        }
        let step = match name {
            "p" => {
                // Those in a text box have the number of the paragraph it hangs on
                if self.open.is_empty() {
                    self.count += 1;
                }
                self.open.push(self.paragraphs.len());
                self.paragraphs.push(Paragraph {
                    part: self.part,
                    number: self.count,
                    heading: None,
                    pieces: Vec::new(),
                    comments: Vec::new(),
                    objects: Vec::new(),
                    style: None,
                    is_heading: None,
                });
                Step::Paragraph
            }
            "r" => {
                self.runs.push(Run::default());
                Step::Run
            }
            "ins" => self.start_change(element, ChangeKind::Inserted)?,
            "del" => self.start_change(element, ChangeKind::Deleted)?,
            "moveTo" => self.start_change(element, ChangeKind::Moved)?,
            "t" | "delText" => {
                if let Some(run) = self.runs.last_mut() {
                    run.is_text = true;
                }
                Step::Text
            }
            _ => {
                self.read_detail(name, element)?;
                Step::Other
            }
        };
        self.path.push(step);
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.skipped == 0 && self.runs.last().is_some_and(|run| run.is_text) {
            self.push(text);
        }
    }

    fn close(&mut self) {
        if self.skipped > 0 {
            self.skipped -= 1;
            return;
        }
        match self.path.pop() {
            Some(Step::Paragraph) => {
                self.open.pop();
            }
            Some(Step::Run) => {
                self.runs.pop();
            }
            Some(Step::Change) => {
                self.changes.pop();
            }
            Some(Step::Text) => {
                if let Some(run) = self.runs.last_mut() {
                    run.is_text = false;
                }
            }
            Some(Step::Other) | None => {}
        }
    }
}

impl Reader<'_> {
    /// Reads an element that says something about the open paragraph or run.
    ///
    /// # Errors
    ///
    /// Fails when its attributes are damaged.
    fn read_detail(&mut self, name: &str, element: &Element<'_>) -> Result<(), XmlError> {
        match name {
            "tab" => self.push(" "),
            "br" | "cr" => self.push("\n"),
            "noBreakHyphen" => self.push("-"),
            "pStyle" => {
                let style = element.attribute("val")?;
                if let Some(paragraph) = self.paragraph() {
                    paragraph.style = style;
                }
            }
            "outlineLvl" => {
                let level = element.attribute("val")?;
                if let Some(paragraph) = self.paragraph() {
                    paragraph.is_heading = Some(is_heading_level(level.as_deref()));
                }
            }
            "commentReference" => {
                let id = element.attribute("id")?;
                if let Some(paragraph) = self.paragraph() {
                    paragraph.comments.extend(id);
                }
            }
            "rStyle" => {
                let style = element.attribute("val")?;
                if let Some(run) = self.runs.last_mut() {
                    run.style = style;
                }
            }
            "vanish" => {
                let value = element.attribute("val")?;
                if let Some(run) = self.runs.last_mut() {
                    run.is_hidden = Some(value.is_none_or(|text| is_on(&text)));
                }
            }
            _ => {}
        }
        Ok(())
    }
}
