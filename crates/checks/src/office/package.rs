//! An Office file, which is a ZIP file with many parts.

use std::collections::HashSet;
use std::io::{Cursor, Read};

use zip::ZipArchive;
use zip::result::ZipError;

use crate::error::CheckError;
use crate::xml::{Element, Visitor, XmlError, decode_xml, read_xml};

/// The most bytes that all parts of a file may unpack to. More of them don't fit into the memory of a
/// worker, and a small file that unpacks to so much is meant to do harm.
const MOST_UNPACKED: u64 = 500 * 1024 * 1024;

/// An open Office file.
pub struct Package {
    /// The parts.
    archive: ZipArchive<Cursor<Vec<u8>>>,
    /// How many bytes may still be unpacked.
    left: u64,
}

/// Leads from one part to another, or to a place outside of the file.
pub struct Relationship {
    /// The name by which the part refers to it.
    pub id: String,
    /// What the other part is for, such as `comments`.
    pub kind: String,
    /// The name of the other part, or the address of the place outside.
    pub target: String,
    /// Whether it leads out of the file.
    pub is_external: bool,
}

impl Relationship {
    /// Returns whether it leads to another file on a computer. Links to websites and mail addresses are no
    /// secret.
    pub fn leads_to_file(&self) -> bool {
        self.is_external
            && match self.target.split_once(':') {
                // A single letter is a drive
                Some((scheme, _)) => scheme.eq_ignore_ascii_case("file") || scheme.len() == 1,
                None => !self.target.starts_with('#'),
            }
    }
}

impl Package {
    /// Opens a file from its content.
    ///
    /// # Errors
    ///
    /// Fails when the list of its parts is damaged.
    pub fn open(content: Vec<u8>) -> Result<Self, CheckError> {
        Self::with_limit(content, MOST_UNPACKED)
    }

    /// Does what [`Self::open`] says, with a limit for the unpacked bytes.
    ///
    /// # Errors
    ///
    /// Fails when the list of its parts is damaged.
    fn with_limit(content: Vec<u8>, left: u64) -> Result<Self, CheckError> {
        let archive = ZipArchive::new(Cursor::new(content))
            .map_err(|cause| CheckError::Damaged(cause.into()))?;
        Ok(Self { archive, left })
    }

    /// Returns whether there is a part whose name starts like this.
    pub fn has_part_in(&self, folder: &str) -> bool {
        self.archive
            .file_names_raw()
            .any(|name| name.starts_with(folder.as_bytes()) && !name.ends_with(b"/"))
    }

    /// Returns the XML of a part, or `None` when there is no such part.
    ///
    /// # Errors
    ///
    /// Fails when the part is damaged or unpacks to too much.
    pub fn read(&mut self, part: &str) -> Result<Option<String>, CheckError> {
        Ok(self.read_bytes(part)?.map(decode_xml))
    }

    /// Returns the content of a part, or `None` when there is no such part.
    ///
    /// # Errors
    ///
    /// Fails when the part is damaged or unpacks to too much.
    pub fn read_bytes(&mut self, part: &str) -> Result<Option<Vec<u8>>, CheckError> {
        let file = match self.archive.by_name(part) {
            Ok(file) => file,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(cause) => return Err(CheckError::Damaged(cause.into())),
        };
        let mut content = Vec::new();
        // The size in the list of parts may be a lie
        file.take(self.left + 1)
            .read_to_end(&mut content)
            .map_err(|cause| CheckError::Damaged(cause.into()))?;
        self.left = self
            .left
            .checked_sub(content.len() as u64)
            .ok_or(CheckError::UnpacksTooLarge)?;
        Ok(Some(content))
    }

    /// Returns the first `length` bytes of a part. It has none when there is no such part.
    ///
    /// # Errors
    ///
    /// Fails when the part is damaged.
    pub fn read_start(&mut self, part: &str, length: usize) -> Result<Vec<u8>, CheckError> {
        let mut start = Vec::new();
        match self.archive.by_name(part) {
            Ok(file) => file
                .take(length as u64)
                .read_to_end(&mut start)
                .map_err(|cause| CheckError::Damaged(cause.into()))?,
            Err(ZipError::FileNotFound) => 0,
            Err(cause) => return Err(CheckError::Damaged(cause.into())),
        };
        Ok(start)
    }

    /// Returns the names of all parts that start like this, in alphabetical order.
    pub fn parts_in(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<String> = self
            .archive
            .file_names_raw()
            .filter(|name| name.starts_with(folder.as_bytes()) && !name.ends_with(b"/"))
            // Nobody finds a part whose name is damaged, so the report says that it wasn't checked
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect();
        names.sort();
        names
    }

    /// Returns the names of the images and files that a part shows, also those behind its charts and
    /// drawings. If it is one of them itself, it is the only one.
    ///
    /// # Errors
    ///
    /// Fails when a list of what a part leads to is damaged or unpacks to too much.
    pub fn files_behind(&mut self, part: &str) -> Result<Vec<String>, CheckError> {
        let mut files = Vec::new();
        let mut seen = HashSet::new();
        let mut open = vec![part.to_owned()];
        while let Some(part) = open.pop() {
            if part.contains("/media/") || part.contains("/embeddings/") {
                files.push(part);
            } else if seen.insert(part.clone()) {
                let parts = self.relationships(&part)?.into_iter();
                // What all slides share doesn't belong to one of them
                let is_shared = |kind: &str| {
                    ["slide", "slideLayout", "slideMaster", "notesMaster"].contains(&kind)
                };
                open.extend(
                    parts
                        .filter(|part| !part.is_external && !is_shared(&part.kind))
                        .map(|part| part.target),
                );
            }
        }
        Ok(files)
    }

    /// Shows `visitor` everything in a part. Does nothing when there is no such part.
    ///
    /// # Errors
    ///
    /// Fails when the part is damaged or unpacks to too much.
    pub fn visit(&mut self, part: &str, visitor: &mut impl Visitor) -> Result<(), CheckError> {
        if let Some(xml) = self.read(part)? {
            read_xml(&xml, visitor).map_err(|cause| CheckError::Damaged(cause.into()))?;
        }
        Ok(())
    }

    /// Returns where a part leads to. The name of the file itself is empty.
    ///
    /// # Errors
    ///
    /// Fails when the list is damaged or unpacks to too much.
    pub fn relationships(&mut self, part: &str) -> Result<Vec<Relationship>, CheckError> {
        let (folder, name) = part.rsplit_once('/').unwrap_or(("", part));
        let list = if folder.is_empty() {
            format!("_rels/{name}.rels")
        } else {
            format!("{folder}/_rels/{name}.rels")
        };
        let mut reader = Relationships {
            folder,
            found: Vec::new(),
        };
        self.visit(&list, &mut reader)?;
        Ok(reader.found)
    }

    /// Returns the name of the part with the document itself and what kind of document it is, or `None`
    /// for other ZIP files.
    ///
    /// # Errors
    ///
    /// Fails when the lists that say so are damaged.
    pub fn main_part(&mut self) -> Result<Option<(String, String)>, CheckError> {
        let main = self
            .relationships("")?
            .into_iter()
            .find(|relationship| relationship.kind == "officeDocument");
        let Some(main) = main else {
            return Ok(None);
        };
        let mut types = ContentTypes {
            part: &main.target,
            by_name: None,
            by_extension: None,
        };
        self.visit("[Content_Types].xml", &mut types)?;
        let kind = types.by_name.or(types.by_extension);
        Ok(kind.map(|kind| (main.target, kind)))
    }
}

/// Reads where a part leads to.
struct Relationships<'a> {
    /// The folder of the part.
    folder: &'a str,
    /// What was read so far.
    found: Vec<Relationship>,
}

impl Visitor for Relationships<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        if element.name().1 != "Relationship" {
            return Ok(());
        }
        let text = |name| Ok::<_, XmlError>(element.attribute(name)?.unwrap_or_default());
        let target = text("Target")?;
        let is_external = text("TargetMode")? == "External";
        self.found.push(Relationship {
            id: text("Id")?,
            // Both versions of the standard have their own addresses that end alike
            kind: text("Type")?
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_owned(),
            target: if is_external {
                target
            } else {
                resolve(self.folder, &target)
            },
            is_external,
        });
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}

/// Looks up what kind of content a part has.
struct ContentTypes<'a> {
    /// The name of the part.
    part: &'a str,
    /// What the list says about this part.
    by_name: Option<String>,
    /// What the list says about parts with this extension.
    by_extension: Option<String>,
}

impl Visitor for ContentTypes<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let is_about = |name: &str, own: &str| {
            Ok::<_, XmlError>(
                element
                    .attribute(name)?
                    .is_some_and(|value| value.trim_start_matches('/').eq_ignore_ascii_case(own)),
            )
        };
        let extension = self.part.rsplit('.').next().unwrap_or_default();
        match element.name().1 {
            "Override" if is_about("PartName", self.part)? => {
                self.by_name = element.attribute("ContentType")?;
            }
            "Default" if is_about("Extension", extension)? => {
                self.by_extension = element.attribute("ContentType")?;
            }
            _ => {}
        }
        Ok(())
    }

    fn text(&mut self, _text: &str) {}

    fn close(&mut self) {}
}

/// Returns the name of the part that `target` means in a part in `folder`.
fn resolve(folder: &str, target: &str) -> String {
    if let Some(target) = target.strip_prefix('/') {
        return target.to_owned();
    }
    let mut path: Vec<&str> = folder.split('/').filter(|name| !name.is_empty()).collect();
    for name in target.split('/') {
        match name {
            ".." => {
                path.pop();
            }
            "." | "" => {}
            name => path.push(name),
        }
    }
    path.join("/")
}

#[cfg(test)]
mod tests {
    //! Tests how parts are found and how much is unpacked.

    use test_files::word::Document;

    use super::*;

    /// Targets as programs write them.
    mod given_the_target_of_a_relationship {
        use super::*;

        #[test]
        fn when_it_is_resolved_then_it_is_the_name_of_a_part() {
            assert_eq!(resolve("word", "header1.xml"), "word/header1.xml");
            assert_eq!(resolve("word", "/word/header1.xml"), "word/header1.xml");
            assert_eq!(resolve("word", "../docProps/app.xml"), "docProps/app.xml");
            assert_eq!(resolve("", "word/document.xml"), "word/document.xml");
        }
    }

    /// A file whose parts are larger than the limit.
    mod given_a_file_that_unpacks_to_too_much {
        use super::*;

        #[test]
        fn when_a_part_is_read_then_it_stops_at_the_limit() {
            let content = Document::new(&"<w:p/>".repeat(1000)).build();
            let mut package = Package::with_limit(content, 1000).unwrap();

            let result = package.read("word/document.xml");

            assert!(matches!(result, Err(CheckError::UnpacksTooLarge)));
        }
    }
}
