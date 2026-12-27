//! Puts the parts of an Office file together.

use std::io::{Cursor, Write};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// Returns the part with the properties that all kinds of documents have.
pub fn core_properties(content: &str) -> String {
    format!(
        "<cp:coreProperties xmlns:cp='http://schemas.openxmlformats.org/package/2006/metadata/core-properties' \
         xmlns:dc='http://purl.org/dc/elements/1.1/' xmlns:dcterms='http://purl.org/dc/terms/'>{content}</cp:coreProperties>"
    )
}

/// The start of the addresses that say what a part is for.
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// An Office file.
#[derive(Default)]
pub struct Package {
    /// The names and contents of its parts.
    parts: Vec<(String, String)>,
    /// The list of content types.
    types: String,
}

impl Package {
    /// Adds a part.
    pub fn add(&mut self, name: &str, content: impl Into<String>) {
        self.parts.push((name.to_owned(), content.into()));
    }

    /// Says which kind of content a part has.
    pub fn add_type(&mut self, name: &str, content_type: &str) {
        self.types += &format!("<Override PartName='/{name}' ContentType='{content_type}'/>");
    }

    /// Adds the list of what a part leads to, as pairs of a purpose and a target. Targets
    /// with a colon and files that formulas use are outside of the file.
    pub fn add_relationships(&mut self, name: &str, targets: &[(&str, &str)]) {
        let entries: String = targets
            .iter()
            .enumerate()
            .map(|(index, (kind, target))| {
                let mode = if target.contains(':') || *kind == "externalLinkPath" { " TargetMode='External'" } else { "" };
                format!("<Relationship Id='r{index}' Type='{RELATIONSHIPS}/{kind}' Target='{target}'{mode}/>")
            })
            .collect();
        self.add(
            name,
            format!(
                "<Relationships xmlns='http://schemas.openxmlformats.org/package/2006/relationships'>{entries}</Relationships>"
            ),
        );
    }

    /// Returns the bytes of the file.
    ///
    /// # Panics
    ///
    /// Panics when there are more parts than fit into a ZIP file.
    #[expect(clippy::expect_used, reason = "memory can always be written to")]
    pub fn build(mut self) -> Vec<u8> {
        let types = std::mem::take(&mut self.types);
        self.add(
            "[Content_Types].xml",
            format!(
                "<Types xmlns='http://schemas.openxmlformats.org/package/2006/content-types'>\
                 <Default Extension='xml' ContentType='application/xml'/>{types}</Types>"
            ),
        );
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in self.parts {
            writer
                .start_file(name, SimpleFileOptions::default())
                .expect("the name is short");
            writer
                .write_all(content.as_bytes())
                .expect("there is enough memory");
        }
        writer.finish().expect("there are few parts").into_inner()
    }
}
