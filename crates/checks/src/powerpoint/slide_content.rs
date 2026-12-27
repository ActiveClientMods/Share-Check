//! Reads what is on a slide or on the page with its notes.

use super::area::{Area, Scale};
use crate::error::CheckError;
use crate::office::Package;
use crate::report::Concealment;
use crate::text::excerpt;
use crate::xml::{Element, Visitor, XmlError};

/// What matters of a slide or of the page with its notes.
#[derive(Default)]
pub struct SlideContent {
    /// Whether the slide is left out of the show.
    pub is_hidden: bool,
    /// Its title, if it has one.
    pub title: Option<String>,
    /// All its text, with a line for each paragraph. Dates, numbers of slides and the like are left out.
    pub text: String,
    /// The objects that people don't see.
    pub concealed: Vec<ConcealedObject>,
}

/// An object that people don't see.
pub struct ConcealedObject {
    /// Its name.
    pub name: String,
    /// Its text. It is empty for images.
    pub text: String,
    /// What someone wrote to describe it.
    pub description: String,
    /// Why people don't see it.
    pub reason: Concealment,
}

/// Reads the slide or the page with notes in the part with this name. Objects are only compared with the
/// size of the slide if it is given.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_content(
    package: &mut Package,
    part: &str,
    slide_size: Option<(f64, f64)>,
) -> Result<SlideContent, CheckError> {
    let mut reader = Reader {
        slide_size,
        content: SlideContent::default(),
        path: Vec::new(),
        objects: Vec::new(),
        skipped: 0,
    };
    package.visit(part, &mut reader)?;
    Ok(reader.content)
}

/// An open object: a shape, an image, a table, a chart or a group of them.
#[derive(Default)]
struct Object {
    /// Its name.
    name: String,
    /// What someone wrote to describe it.
    description: String,
    /// Its text and that of the objects in it which nobody sees either.
    text: String,
    /// Whether someone switched it off.
    is_hidden: bool,
    /// Whether it is in a group that nobody sees.
    is_in_concealed: bool,
    /// What the slide uses it for.
    role: Role,
    /// Whether it shows something without text, such as an image or a chart.
    has_picture: bool,
    /// Whether it shows another file. Add-ins keep their own data in such objects and hide them.
    is_file: bool,
    /// Where it lies in the measures of its group. Without it, it lies where the layout says.
    area: Option<Area>,
    /// What a group calls its own area for the objects in it.
    inner_area: Area,
    /// Whether it is turned.
    is_turned: bool,
    /// Leads from the measures of its group to the slide. It has none in a turned group.
    scale: Option<Scale>,
}

/// What a slide uses an object for.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Role {
    /// It is part of the content.
    #[default]
    Content,
    /// It is the title.
    Title,
    /// It is a date, the number of the slide or something else that is on every slide.
    Repeated,
}

impl Object {
    /// Returns why people don't see it, or `None` when they do.
    fn concealment(&self, slide_size: Option<(f64, f64)>) -> Option<Concealment> {
        if self.is_hidden {
            return Some(Concealment::Hidden);
        }
        // Titles are put there on purpose, so screen readers can say them
        if self.role == Role::Title {
            return None;
        }
        let area = self.scale?.apply(self.area?);
        let area = if self.is_turned { area.turned() } else { area };
        area.is_beside(slide_size?)
            .then_some(Concealment::BesideSlide)
    }

    /// Returns the scale for the objects in it.
    fn inner_scale(&self) -> Option<Scale> {
        if self.is_turned {
            return None;
        }
        let scale = self.scale?;
        Some(
            self.area
                .map_or(scale, |area| scale.of_group(area, self.inner_area)),
        )
    }
}

/// An open element.
enum Step {
    /// An object.
    Object,
    /// A piece of text.
    Text,
    /// Something else.
    Other,
}

/// Reads the objects of a slide.
struct Reader {
    /// The width and height of the slide.
    slide_size: Option<(f64, f64)>,
    /// What was read so far.
    content: SlideContent,
    /// The open elements.
    path: Vec<Step>,
    /// The open objects, with the outermost first.
    objects: Vec<Object>,
    /// How many elements are open that are not read.
    skipped: usize,
}

impl Reader {
    /// Starts an object.
    fn start_object(&mut self) {
        let object = match self.objects.last() {
            Some(group) => Object {
                is_in_concealed: group.is_in_concealed
                    || group.concealment(self.slide_size).is_some(),
                scale: group.inner_scale(),
                ..Object::default()
            },
            None => Object {
                scale: Some(Scale::default()),
                ..Object::default()
            },
        };
        self.objects.push(object);
    }

    /// Ends the innermost object and keeps it if people don't see it.
    fn end_object(&mut self) {
        let Some(object) = self.objects.pop() else {
            return;
        };
        if object.role == Role::Title && self.content.title.is_none() {
            self.content.title = excerpt(&object.text);
        }
        if object.is_in_concealed {
            if let Some(group) = self.objects.last_mut() {
                add_line(&mut group.text);
                group.text += &object.text;
                group.has_picture |= object.has_picture && !object.is_file && !group.is_file;
            }
            return;
        }
        let is_empty = object.text.trim().is_empty() && (!object.has_picture || object.is_file);
        if let Some(reason) = object.concealment(self.slide_size)
            && object.role != Role::Repeated
            && !is_empty
        {
            self.content.concealed.push(ConcealedObject {
                name: object.name,
                text: object.text,
                description: object.description,
                reason,
            });
        }
    }

    /// Reads an element that says something about the innermost object.
    ///
    /// # Errors
    ///
    /// Fails when its attributes are damaged.
    fn read_detail(&mut self, name: &str, element: &Element<'_>) -> Result<(), XmlError> {
        let Some(object) = self.objects.last_mut() else {
            return Ok(());
        };
        let text = |name| Ok::<_, XmlError>(element.attribute(name)?.unwrap_or_default());
        // A missing or broken number is like no number, as it only decides about the place
        let number = |name| Ok::<_, XmlError>(text(name)?.parse::<f64>().unwrap_or_default());
        match name {
            "cNvPr" => {
                object.name = text("name")?;
                object.description = text("descr")?;
                object.is_hidden = is_on(&text("hidden")?);
            }
            "ph" => {
                object.role = match text("type")?.as_str() {
                    "title" | "ctrTitle" => Role::Title,
                    "dt" | "ftr" | "hdr" | "sldNum" => Role::Repeated,
                    _ => Role::Content,
                };
            }
            "xfrm" => object.is_turned = number("rot")? != 0.0,
            "off" => {
                let area = object.area.get_or_insert_default();
                (area.x, area.y) = (number("x")?, number("y")?);
            }
            // Extensions have the same name, but no size
            "ext" if element.attribute("cx")?.is_some() => {
                let area = object.area.get_or_insert_default();
                (area.width, area.height) = (number("cx")?, number("cy")?);
            }
            "chOff" => (object.inner_area.x, object.inner_area.y) = (number("x")?, number("y")?),
            "chExt" => {
                (object.inner_area.width, object.inner_area.height) =
                    (number("cx")?, number("cy")?);
            }
            "blip" => object.has_picture = true,
            "graphicData" => {
                let kind = text("uri")?;
                object.is_file = kind.ends_with("/ole");
                object.has_picture = !kind.ends_with("/table");
            }
            "p" | "br" => {
                add_line(&mut object.text);
                add_line(&mut self.content.text);
            }
            _ => {}
        }
        Ok(())
    }
}

impl Visitor for Reader {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (_, name) = element.name();
        // A copy for old programs
        if self.skipped > 0 || name == "Fallback" {
            self.skipped += 1;
            return Ok(());
        }
        let step = match name {
            "sp" | "pic" | "graphicFrame" | "grpSp" | "cxnSp" => {
                self.start_object();
                Step::Object
            }
            "t" => Step::Text,
            "sld" => {
                let show = element.attribute("show")?;
                self.content.is_hidden = show.is_some_and(|value| !is_on(&value));
                Step::Other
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
        if self.skipped == 0
            && matches!(self.path.last(), Some(Step::Text))
            && let Some(object) = self.objects.last_mut()
        {
            object.text += text;
            if object.role != Role::Repeated {
                self.content.text += text;
            }
        }
    }

    fn close(&mut self) {
        if self.skipped > 0 {
            self.skipped -= 1;
        } else if matches!(self.path.pop(), Some(Step::Object)) {
            self.end_object();
        }
    }
}

/// Starts a new line, unless there is an empty one.
fn add_line(text: &mut String) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
}

/// Returns whether the value of an attribute means yes.
fn is_on(value: &str) -> bool {
    matches!(value, "1" | "true")
}
