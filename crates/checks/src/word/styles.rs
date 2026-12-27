//! The styles of a Word document.

use std::collections::HashMap;

use super::is_word;
use crate::xml::{Element, Visitor, XmlError};

/// The most styles that are based on one another. A damaged file can make them go round in circles.
const LONGEST_CHAIN: usize = 50;

/// The styles of a document by their identifiers.
#[derive(Default)]
pub struct Styles {
    /// The styles.
    styles: HashMap<String, Style>,
    /// The style of paragraphs that name none.
    default_paragraph: Option<String>,
    /// The identifier of the style that is being read.
    open: Option<String>,
    /// How many elements are open that hold an older version of the style.
    old_versions: usize,
    /// For each open element whether it holds an older version of the style.
    path: Vec<bool>,
}

/// What a style says itself.
#[derive(Default)]
struct Style {
    /// The style that it is based on.
    parent: Option<String>,
    /// Whether text is hidden, if it says so.
    is_hidden: Option<bool>,
    /// Whether it is for headings, if it says so.
    is_heading: Option<bool>,
}

impl Styles {
    /// Returns the style of a paragraph that names this one, or none.
    pub fn paragraph<'a>(&'a self, named: Option<&'a str>) -> Option<&'a str> {
        named.or(self.default_paragraph.as_deref())
    }

    /// Returns whether text with this style is hidden.
    pub fn is_hidden(&self, id: &str) -> bool {
        self.first(id, |style| style.is_hidden)
    }

    /// Returns whether paragraphs with this style are headings.
    pub fn is_heading(&self, id: &str) -> bool {
        self.first(id, |style| style.is_heading)
    }

    /// Asks a style and those it is based on until one has an answer.
    fn first(&self, id: &str, ask: impl Fn(&Style) -> Option<bool>) -> bool {
        let mut next = self.styles.get(id);
        for _ in 0..LONGEST_CHAIN {
            let Some(style) = next else {
                break;
            };
            if let Some(answer) = ask(style) {
                return answer;
            }
            next = style
                .parent
                .as_ref()
                .and_then(|parent| self.styles.get(parent));
        }
        false
    }

    /// Returns the style that is being read.
    fn current(&mut self) -> Option<&mut Style> {
        self.styles.get_mut(self.open.as_ref()?)
    }
}

impl Visitor for Styles {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (namespace, name) = element.name();
        let is_old = name.ends_with("PrChange");
        self.path.push(is_old);
        self.old_versions += usize::from(is_old);
        if !is_word(namespace) || self.old_versions > 0 {
            return Ok(());
        }
        let value = element.attribute("val")?;
        match name {
            "style" => {
                let id = element.attribute("styleId")?.unwrap_or_default();
                let is_default = element
                    .attribute("default")?
                    .is_some_and(|text| is_on(&text));
                if is_default && element.attribute("type")?.as_deref() == Some("paragraph") {
                    self.default_paragraph = Some(id.clone());
                }
                self.styles.insert(id.clone(), Style::default());
                self.open = Some(id);
            }
            "basedOn" => {
                if let Some(style) = self.current() {
                    style.parent = value;
                }
            }
            "name" => {
                // Word translates the names it shows but not those in the file
                let is_heading =
                    value.is_some_and(|name| name.to_lowercase().starts_with("heading "));
                if is_heading && let Some(style) = self.current() {
                    style.is_heading = Some(true);
                }
            }
            "outlineLvl" => {
                if let Some(style) = self.current() {
                    style.is_heading = Some(is_heading_level(value.as_deref()));
                }
            }
            "vanish" => {
                if let Some(style) = self.current() {
                    style.is_hidden = Some(value.is_none_or(|text| is_on(&text)));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {
        self.old_versions -= usize::from(self.path.pop().unwrap_or_default());
    }
}

/// Returns whether a switch in a Word file is on. Those without a value are on.
pub fn is_on(value: &str) -> bool {
    !["0", "false", "off"].contains(&value)
}

/// Returns whether an outline level is one of a heading. The last one stands for normal text.
pub fn is_heading_level(level: Option<&str>) -> bool {
    level.is_some_and(|level| level != "9")
}
