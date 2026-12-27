//! Builds Excel files. The content of sheets and lists is given as the XML that is in the file.

use crate::office::{Package, core_properties};

/// The attributes that say what the elements and prefixes stand for.
const NAMESPACES: &str = "xmlns='http://schemas.openxmlformats.org/spreadsheetml/2006/main' \
    xmlns:r='http://schemas.openxmlformats.org/officeDocument/2006/relationships'";

/// An Excel workbook.
#[derive(Default)]
pub struct Workbook {
    /// The sheets.
    sheets: Vec<Sheet>,
    /// The texts that cells share.
    shared_strings: Option<String>,
    /// The people who wrote newer comments.
    people: Option<String>,
    /// The places of other files that formulas use.
    links: Vec<&'static str>,
    /// The properties.
    core: Option<String>,
    /// The folder it was saved in.
    folder: Option<&'static str>,
    /// The names of other files inside.
    files: Vec<&'static str>,
}

/// A sheet.
struct Sheet {
    /// Its name.
    name: &'static str,
    /// Whether people see it: `visible`, `hidden` or `veryHidden`.
    state: &'static str,
    /// Its columns and cells.
    content: String,
    /// Where it leads to: a purpose, a target and the content of a part.
    parts: Vec<(&'static str, String, Option<String>)>,
    /// The images and files on it: purpose, name and content.
    objects: Vec<(&'static str, &'static str, Vec<u8>)>,
}

impl Workbook {
    /// Adds a sheet. The state is `visible`, `hidden` or `veryHidden`.
    #[must_use]
    pub fn sheet(mut self, name: &'static str, state: &'static str, content: &str) -> Self {
        self.sheets.push(Sheet {
            name,
            state,
            content: content.to_owned(),
            parts: Vec::new(),
            objects: Vec::new(),
        });
        self
    }

    /// Adds something that the last sheet leads to.
    fn part(mut self, kind: &'static str, target: String, content: Option<String>) -> Self {
        if let Some(sheet) = self.sheets.last_mut() {
            sheet.parts.push((kind, target, content));
        }
        self
    }

    /// Adds notes to the last sheet, which is what Excel calls the older comments.
    #[must_use]
    pub fn comments(self, content: &str) -> Self {
        let name = format!("notes{}.xml", self.sheets.len());
        let xml = format!("<comments {NAMESPACES}>{content}</comments>");
        self.part("comments", name, Some(xml))
    }

    /// Adds newer comments to the last sheet.
    #[must_use]
    pub fn threads(self, content: &str) -> Self {
        let name = format!("threads{}.xml", self.sheets.len());
        let xml = format!("<ThreadedComments>{content}</ThreadedComments>");
        self.part("threadedComment", name, Some(xml))
    }

    /// Adds a link to a place outside of the file to the last sheet.
    #[must_use]
    pub fn hyperlink(self, target: &str) -> Self {
        self.part("hyperlink", target.to_owned(), None)
    }

    /// Adds an image or file to the drawing on the last sheet. The kind says what it is for, such as `image` or `package`, and the name is the
    /// one in the folder of the document, such as `media/image1.jpeg`.
    #[must_use]
    pub fn object(mut self, kind: &'static str, name: &'static str, content: Vec<u8>) -> Self {
        if let Some(sheet) = self.sheets.last_mut() {
            sheet.objects.push((kind, name, content));
        }
        self
    }

    /// Adds the people who wrote newer comments.
    #[must_use]
    pub fn people(mut self, content: &str) -> Self {
        self.people = Some(format!("<personList>{content}</personList>"));
        self
    }

    /// Adds the texts that cells share.
    #[must_use]
    pub fn shared_strings(mut self, content: &str) -> Self {
        self.shared_strings = Some(format!("<sst {NAMESPACES}>{content}</sst>"));
        self
    }

    /// Adds a file that formulas use.
    #[must_use]
    pub fn link(mut self, target: &'static str) -> Self {
        self.links.push(target);
        self
    }

    /// Adds properties.
    #[must_use]
    pub fn core(mut self, content: &str) -> Self {
        self.core = Some(core_properties(content));
        self
    }

    /// Adds the folder it was saved in.
    #[must_use]
    pub fn folder(mut self, folder: &'static str) -> Self {
        self.folder = Some(folder);
        self
    }

    /// Adds another file, such as `xl/media/image1.png`.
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
            "xl/workbook.xml",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml",
        );
        let mut main = vec![("officeDocument", "xl/workbook.xml")];
        if let Some(core) = self.core {
            main.push(("metadata/core-properties", "docProps/core.xml"));
            package.add("docProps/core.xml", core);
        }
        package.add_relationships("_rels/.rels", &main);

        let mut targets: Vec<(&str, String)> = Vec::new();
        let mut list = String::new();
        for (index, sheet) in self.sheets.into_iter().enumerate() {
            let Sheet {
                name,
                state,
                content,
                parts,
                objects,
            } = sheet;
            list += &format!(
                "<sheet name='{name}' sheetId='{}' state='{state}' r:id='r{index}'/>",
                index + 1
            );
            targets.push(("worksheet", format!("sheet{index}.xml")));
            package.add(
                &format!("xl/sheet{index}.xml"),
                format!("<worksheet {NAMESPACES}>{content}</worksheet>"),
            );
            let drawing = format!("drawing{index}.xml");
            let mut links: Vec<(&str, &str)> = parts
                .iter()
                .map(|(kind, target, _)| (*kind, target.as_str()))
                .collect();
            if !objects.is_empty() {
                links.push(("drawing", &drawing));
                package.add(&format!("xl/{drawing}"), "<wsDr/>");
                let targets: Vec<(&str, &str)> = objects
                    .iter()
                    .map(|(kind, name, _)| (*kind, *name))
                    .collect();
                package.add_relationships(&format!("xl/_rels/{drawing}.rels"), &targets);
            }
            package.add_relationships(&format!("xl/_rels/sheet{index}.xml.rels"), &links);
            for (_, target, content) in parts {
                if let Some(content) = content {
                    package.add(&format!("xl/{target}"), content);
                }
            }
            for (_, name, content) in objects {
                package.add(&format!("xl/{name}"), content);
            }
        }
        for (index, target) in self.links.into_iter().enumerate() {
            targets.push(("externalLink", format!("link{index}.xml")));
            package.add(&format!("xl/link{index}.xml"), "<externalLink/>");
            package.add_relationships(
                &format!("xl/_rels/link{index}.xml.rels"),
                // Excel also writes a shorter path for files in the same folder
                &[
                    (
                        "externalLinkPath",
                        target.rsplit('/').next().unwrap_or(target),
                    ),
                    ("externalLinkPath", target),
                ],
            );
        }
        for (kind, content) in [
            ("sharedStrings", self.shared_strings),
            ("person", self.people),
        ] {
            if let Some(content) = content {
                targets.push((kind, format!("{kind}.xml")));
                package.add(&format!("xl/{kind}.xml"), content);
            }
        }
        let targets: Vec<(&str, &str)> = targets
            .iter()
            .map(|(kind, target)| (*kind, target.as_str()))
            .collect();
        package.add_relationships("xl/_rels/workbook.xml.rels", &targets);

        let folder = self.folder.map(|folder| {
            format!("<x15ac:absPath xmlns:x15ac='http://schemas.microsoft.com/office/spreadsheetml/2010/11/ac' url='{folder}'/>")
        });
        package.add(
            "xl/workbook.xml",
            format!(
                "<workbook {NAMESPACES}>{}<sheets>{list}</sheets></workbook>",
                folder.unwrap_or_default()
            ),
        );
        for name in self.files {
            package.add(name, "Invented content");
        }
        package.build()
    }
}
