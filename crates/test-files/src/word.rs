//! Builds Word files. Texts are given as the XML that is in the file, with the prefix `w`.

use crate::office::{Package, core_properties};

/// The start of the attributes that say what the prefixes stand for.
const NAMESPACES: &str = "xmlns:w='http://schemas.openxmlformats.org/wordprocessingml/2006/main' \
    xmlns:mc='http://schemas.openxmlformats.org/markup-compatibility/2006' \
    xmlns:wps='http://schemas.microsoft.com/office/word/2010/wordprocessingShape' \
    xmlns:a='http://schemas.openxmlformats.org/drawingml/2006/main' \
    xmlns:o='urn:schemas-microsoft-com:office:office' \
    xmlns:r='http://schemas.openxmlformats.org/officeDocument/2006/relationships'";

/// A Word document.
pub struct Document {
    /// The parts of the text: name of the part, outermost element and content.
    texts: Vec<(&'static str, &'static str, String)>,
    /// The parts with properties: name of the part, purpose and content.
    properties: Vec<(&'static str, &'static str, String)>,
    /// The names of other files inside.
    files: Vec<&'static str>,
    /// The images and files that the main text shows: purpose, name and content.
    objects: Vec<(&'static str, &'static str, Vec<u8>)>,
}

impl Document {
    /// Creates a document with this main text.
    #[must_use]
    pub fn new(body: &str) -> Self {
        Self {
            texts: vec![("document", "document", format!("<w:body>{body}</w:body>"))],
            properties: Vec::new(),
            files: Vec::new(),
            objects: Vec::new(),
        }
    }

    /// Adds a part with text.
    fn text(mut self, name: &'static str, element: &'static str, content: &str) -> Self {
        self.texts.push((name, element, content.to_owned()));
        self
    }

    /// Adds the text at the top of pages.
    #[must_use]
    pub fn header(self, content: &str) -> Self {
        self.text("header", "hdr", content)
    }

    /// Adds the notes at the bottom of pages.
    #[must_use]
    pub fn footnotes(self, content: &str) -> Self {
        self.text("footnotes", "footnotes", content)
    }

    /// Adds comments.
    #[must_use]
    pub fn comments(self, content: &str) -> Self {
        self.text("comments", "comments", content)
    }

    /// Adds styles.
    #[must_use]
    pub fn styles(self, content: &str) -> Self {
        self.text("styles", "styles", content)
    }

    /// Adds the properties that all kinds of documents have.
    #[must_use]
    pub fn core(mut self, content: &str) -> Self {
        let xml = core_properties(content);
        self.properties
            .push(("docProps/core.xml", "metadata/core-properties", xml));
        self
    }

    /// Adds the properties that only Office files have.
    #[must_use]
    pub fn app(mut self, content: &str) -> Self {
        let xml = format!(
            "<Properties xmlns='http://schemas.openxmlformats.org/officeDocument/2006/extended-properties'>{content}</Properties>"
        );
        self.properties
            .push(("docProps/app.xml", "extended-properties", xml));
        self
    }

    /// Adds properties that a user made up.
    #[must_use]
    pub fn custom(mut self, content: &str) -> Self {
        let xml = format!(
            "<Properties xmlns='http://schemas.openxmlformats.org/officeDocument/2006/custom-properties' \
             xmlns:vt='http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes'>{content}</Properties>"
        );
        self.properties
            .push(("docProps/custom.xml", "custom-properties", xml));
        self
    }

    /// Adds another file, such as `word/media/image1.png`.
    #[must_use]
    pub fn file(mut self, name: &'static str) -> Self {
        self.files.push(name);
        self
    }

    /// Adds an image or file that the main text shows. The kind says what it is for, such as `image` or `package`, and the name is the
    /// one in the folder of the document, such as `media/image1.jpeg`.
    /// The text refers to the first one as `r0`, if there are no other parts with text.
    #[must_use]
    pub fn object(mut self, kind: &'static str, name: &'static str, content: Vec<u8>) -> Self {
        self.objects.push((kind, name, content));
        self
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(self) -> Vec<u8> {
        let mut package = Package::default();
        package.add_type(
            "word/document.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
        );
        let mut main = vec![("officeDocument", "word/document.xml")];
        main.extend(self.properties.iter().map(|(name, kind, _)| (*kind, *name)));
        package.add_relationships("_rels/.rels", &main);

        let parts: Vec<(&str, String)> = self
            .texts
            .iter()
            .skip(1)
            .map(|(name, ..)| (*name, format!("{name}.xml")))
            .collect();
        let objects = self.objects.iter().map(|(kind, name, _)| (*kind, *name));
        let parts: Vec<(&str, &str)> = parts
            .iter()
            .map(|(kind, target)| (*kind, target.as_str()))
            .chain(objects)
            .collect();
        package.add_relationships("word/_rels/document.xml.rels", &parts);

        for (name, element, content) in self.texts {
            package.add(
                &format!("word/{name}.xml"),
                format!("<?xml version='1.0'?><w:{element} {NAMESPACES}>{content}</w:{element}>"),
            );
        }
        for (name, _, xml) in self.properties {
            package.add(name, xml);
        }
        for (_, name, content) in self.objects {
            package.add(&format!("word/{name}"), content);
        }
        for name in self.files {
            package.add(name, "Invented content");
        }
        package.build()
    }
}
