//! Builds PowerPoint files. The content of slides and comments is given as the XML that is in the file.

use crate::office::{Package, core_properties};

/// The attributes that say what the prefixes stand for.
const NAMESPACES: &str = "xmlns:p='http://schemas.openxmlformats.org/presentationml/2006/main' \
    xmlns:a='http://schemas.openxmlformats.org/drawingml/2006/main' \
    xmlns:mc='http://schemas.openxmlformats.org/markup-compatibility/2006' \
    xmlns:p188='http://schemas.microsoft.com/office/powerpoint/2018/8/main' \
    xmlns:r='http://schemas.openxmlformats.org/officeDocument/2006/relationships'";

/// The width and height of a slide.
pub const SLIDE_SIZE: (i64, i64) = (12_192_000, 6_858_000);

/// Returns a text box with this name and text. Its place is `x`, `y`, width and height. The attributes are
/// those of its name, such as `hidden='1'`.
#[must_use]
pub fn text_box(name: &str, attributes: &str, area: [i64; 4], text: &str) -> String {
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id='4' name='{name}' {attributes}><a:extLst><a:ext uri='{{0}}'/></a:extLst></p:cNvPr>\
         <p:nvPr/></p:nvSpPr><p:spPr>{}</p:spPr>{}</p:sp>",
        frame("a", area, ""),
        text_body(text)
    )
}

/// Returns an object that lies where the layout says. The role is the one that the slide has for it, such as
/// `title`, `body` or `sldNum`.
#[must_use]
pub fn placeholder(role: &str, text: &str) -> String {
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id='2' name='Placeholder'/><p:nvPr><p:ph type='{role}'/></p:nvPr></p:nvSpPr>\
         <p:spPr/>{}</p:sp>",
        text_body(text)
    )
}

/// Returns an image with this name. The attributes are those of its name.
#[must_use]
pub fn picture(name: &str, attributes: &str, area: [i64; 4]) -> String {
    format!(
        "<p:pic><p:nvPicPr><p:cNvPr id='5' name='{name}' {attributes}/><p:nvPr/></p:nvPicPr>\
         <p:blipFill><a:blip r:embed='r9'/></p:blipFill><p:spPr>{}</p:spPr></p:pic>",
        frame("a", area, "")
    )
}

/// Returns a table, a chart or a file on a slide. The kind is the end of its address, such as `table`.
#[must_use]
pub fn graphic(name: &str, attributes: &str, kind: &str, content: &str) -> String {
    format!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id='6' name='{name}' {attributes}/><p:nvPr/></p:nvGraphicFramePr>{}\
         <a:graphic><a:graphicData uri='http://schemas.openxmlformats.org/drawingml/2006/{kind}'>{content}</a:graphicData>\
         </a:graphic></p:graphicFrame>",
        frame("p", [0, 0, 100, 100], "")
    )
}

/// Returns a group. The objects in it are placed as if the group had the area `inside`.
#[must_use]
pub fn group(attributes: &str, area: [i64; 4], inside: [i64; 4], objects: &str) -> String {
    let [x, y, width, height] = inside;
    let inside = format!("<a:chOff x='{x}' y='{y}'/><a:chExt cx='{width}' cy='{height}'/>");
    format!(
        "<p:grpSp><p:nvGrpSpPr><p:cNvPr id='7' name='Group' {attributes}/><p:nvPr/></p:nvGrpSpPr>\
         <p:grpSpPr>{}</p:grpSpPr>{objects}</p:grpSp>",
        frame("a", area, &inside)
    )
}

/// Returns text with a paragraph for each line.
#[must_use]
pub fn text_body(text: &str) -> String {
    let paragraphs: String = text
        .lines()
        .map(|line| format!("<a:p><a:r><a:t>{line}</a:t></a:r></a:p>"))
        .collect();
    format!("<p:txBody><a:bodyPr/>{paragraphs}</p:txBody>")
}

/// Returns where an object lies.
fn frame(prefix: &str, [x, y, width, height]: [i64; 4], inside: &str) -> String {
    format!(
        "<{prefix}:xfrm><a:off x='{x}' y='{y}'/><a:ext cx='{width}' cy='{height}'/>{inside}</{prefix}:xfrm>"
    )
}

/// A PowerPoint presentation.
#[derive(Default)]
pub struct Presentation {
    /// The slides.
    slides: Vec<Slide>,
    /// Who wrote comments: a purpose and the content of a part.
    authors: Vec<(&'static str, String)>,
    /// The properties.
    core: Option<String>,
    /// The names of other files inside.
    files: Vec<&'static str>,
}

/// A slide.
struct Slide {
    /// The attributes of the slide, such as `show='0'`.
    attributes: &'static str,
    /// The objects on it.
    objects: String,
    /// Where it leads to: a purpose, a target and the content of a part.
    parts: Vec<(&'static str, String, Option<Vec<u8>>)>,
}

impl Presentation {
    /// Adds a slide with these objects.
    #[must_use]
    pub fn slide(self, objects: &str) -> Self {
        self.slide_with("", objects)
    }

    /// Adds a slide that is left out of the show.
    #[must_use]
    pub fn hidden_slide(self, objects: &str) -> Self {
        self.slide_with("show='0'", objects)
    }

    /// Adds a slide with these attributes.
    fn slide_with(mut self, attributes: &'static str, objects: &str) -> Self {
        self.slides.push(Slide {
            attributes,
            objects: objects.to_owned(),
            parts: Vec::new(),
        });
        self
    }

    /// Adds something that the last slide leads to.
    fn part(mut self, kind: &'static str, target: String, content: Option<Vec<u8>>) -> Self {
        if let Some(slide) = self.slides.last_mut() {
            slide.parts.push((kind, target, content));
        }
        self
    }

    /// Adds the page with notes to the last slide.
    #[must_use]
    pub fn notes(self, objects: &str) -> Self {
        let name = format!("notes{}.xml", self.slides.len());
        let xml = format!(
            "<p:notes {NAMESPACES}><p:cSld><p:spTree>{objects}</p:spTree></p:cSld></p:notes>"
        );
        self.part("notesSlide", name, Some(xml.into_bytes()))
    }

    /// Adds comments to the last slide as old versions write them.
    #[must_use]
    pub fn comments(self, content: &str) -> Self {
        let name = format!("comments{}.xml", self.slides.len());
        let xml = format!("<p:cmLst {NAMESPACES}>{content}</p:cmLst>");
        self.part("comments", name, Some(xml.into_bytes()))
    }

    /// Adds comments to the last slide as new versions write them.
    #[must_use]
    pub fn threads(self, content: &str) -> Self {
        let name = format!("threads{}.xml", self.slides.len());
        let xml = format!("<p188:cmLst {NAMESPACES}>{content}</p188:cmLst>");
        self.part("comments", name, Some(xml.into_bytes()))
    }

    /// Adds a link to a place outside of the file to the last slide. The kind is `hyperlink` or `image`.
    #[must_use]
    pub fn link(self, kind: &'static str, target: &str) -> Self {
        self.part(kind, target.to_owned(), None)
    }

    /// Adds an image or file to the last slide. The kind says what it is for, such as `image` or `package`, and the name is the
    /// one in the folder of the document, such as `media/image1.jpeg`.
    #[must_use]
    pub fn object(self, kind: &'static str, name: &str, content: Vec<u8>) -> Self {
        self.part(kind, name.to_owned(), Some(content))
    }

    /// Adds those who wrote old comments.
    #[must_use]
    pub fn comment_authors(mut self, content: &str) -> Self {
        let xml = format!("<p:cmAuthorLst {NAMESPACES}>{content}</p:cmAuthorLst>");
        self.authors.push(("commentAuthors", xml));
        self
    }

    /// Adds those who wrote new comments.
    #[must_use]
    pub fn authors(mut self, content: &str) -> Self {
        let xml = format!("<p188:authorLst {NAMESPACES}>{content}</p188:authorLst>");
        self.authors.push(("authors", xml));
        self
    }

    /// Adds properties.
    #[must_use]
    pub fn core(mut self, content: &str) -> Self {
        self.core = Some(core_properties(content));
        self
    }

    /// Adds another file, such as `ppt/media/image1.png`.
    #[must_use]
    pub fn file(mut self, name: &'static str) -> Self {
        self.files.push(name);
        self
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(self) -> Vec<u8> {
        let mut package = Package::default();
        package.add_type(
            "ppt/presentation.xml",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml",
        );
        let mut main = vec![("officeDocument", "ppt/presentation.xml")];
        if let Some(core) = self.core {
            main.push(("metadata/core-properties", "docProps/core.xml"));
            package.add("docProps/core.xml", core);
        }
        package.add_relationships("_rels/.rels", &main);

        let mut targets: Vec<(&str, String)> = Vec::new();
        let mut list = String::new();
        for (index, slide) in self.slides.into_iter().enumerate() {
            list += &format!("<p:sldId id='{}' r:id='r{index}'/>", 256 + index);
            targets.push(("slide", format!("slide{index}.xml")));
            add_slide(&mut package, index, slide);
        }
        for (kind, xml) in self.authors {
            targets.push((kind, format!("{kind}.xml")));
            package.add(&format!("ppt/{kind}.xml"), xml);
        }
        let targets: Vec<(&str, &str)> = targets
            .iter()
            .map(|(kind, target)| (*kind, target.as_str()))
            .collect();
        package.add_relationships("ppt/_rels/presentation.xml.rels", &targets);

        let (width, height) = SLIDE_SIZE;
        package.add(
            "ppt/presentation.xml",
            format!(
                "<p:presentation {NAMESPACES}><p:sldIdLst>{list}</p:sldIdLst>\
                 <p:sldSz cx='{width}' cy='{height}'/></p:presentation>"
            ),
        );
        for name in self.files {
            package.add(name, "Invented content");
        }
        package.build()
    }
}

/// Adds a slide and everything it leads to.
fn add_slide(package: &mut Package, index: usize, slide: Slide) {
    let Slide {
        attributes,
        objects,
        parts,
    } = slide;
    package.add(
        &format!("ppt/slide{index}.xml"),
        format!(
            "<p:sld {NAMESPACES} {attributes}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id='1' name=''/></p:nvGrpSpPr>\
             <p:grpSpPr>{}</p:grpSpPr>{objects}</p:spTree></p:cSld></p:sld>",
            frame("a", [0; 4], "<a:chOff x='0' y='0'/><a:chExt cx='0' cy='0'/>")
        ),
    );
    let links: Vec<(&str, &str)> = parts
        .iter()
        .map(|(kind, target, _)| (*kind, target.as_str()))
        .collect();
    package.add_relationships(&format!("ppt/_rels/slide{index}.xml.rels"), &links);
    for (_, target, content) in parts {
        if let Some(content) = content {
            package.add(&format!("ppt/{target}"), content);
        }
    }
}
