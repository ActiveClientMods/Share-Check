//! The list of texts that the cells of a workbook share.

use crate::error::CheckError;
use crate::office::Package;
use crate::xml::{Element, Visitor, XmlError};

/// Returns the texts in the part with this name.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_shared_strings(package: &mut Package, name: &str) -> Result<Vec<String>, CheckError> {
    let mut reader = Reader::default();
    package.visit(name, &mut reader)?;
    Ok(reader.texts)
}

/// Reads the texts.
#[derive(Default)]
struct Reader {
    /// The texts so far.
    texts: Vec<String>,
    /// Whether what comes next is text.
    is_text: bool,
    /// How many elements are open that only say how to pronounce a text.
    pronunciation: usize,
}

impl Visitor for Reader {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (_, name) = element.name();
        if self.pronunciation > 0 || name == "rPh" {
            self.pronunciation += 1;
            return Ok(());
        }
        if name == "si" {
            self.texts.push(String::new());
        }
        self.is_text = name == "t";
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.is_text
            && let Some(last) = self.texts.last_mut()
        {
            last.push_str(text);
        }
    }

    fn close(&mut self) {
        self.pronunciation = self.pronunciation.saturating_sub(1);
        self.is_text = false;
    }
}
