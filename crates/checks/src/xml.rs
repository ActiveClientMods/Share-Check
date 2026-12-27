//! Goes through XML. All readers of XML use this, so each treats damage and letters in the same way.

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{LocalName, NamespaceResolver, ResolveResult};
use quick_xml::{NsReader, XmlVersion, escape};
use thiserror::Error;

/// Why XML could not be read.
#[derive(Debug, Error)]
pub enum XmlError {
    /// It breaks the rules of XML.
    #[error("it is no valid XML")]
    Invalid(#[from] quick_xml::Error),
    /// It ends too early or holds something else.
    #[error("the XML is not complete")]
    Incomplete,
}

/// Gets to know what is in XML, from its start to its end.
pub trait Visitor {
    /// Is called when an element starts, also for one without content.
    ///
    /// # Errors
    ///
    /// Fails when its attributes are damaged.
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError>;

    /// Is called for each part of a text.
    fn text(&mut self, text: &str);

    /// Is called when the innermost element ends.
    fn close(&mut self);
}

/// An element that starts.
pub struct Element<'a> {
    /// Knows what the prefixes stand for.
    resolver: &'a NamespaceResolver,
    /// The start as the parser sees it.
    start: &'a BytesStart<'a>,
}

/// An attribute of an element.
pub struct Attribute {
    /// The address that stands for the vocabulary its name is from. It is empty when there is none.
    pub namespace: String,
    /// Its name without a prefix.
    pub name: String,
    /// Its value.
    pub value: String,
}

impl<'a> Element<'a> {
    /// Returns the namespace and the name of the element without a prefix. The namespace is empty when
    /// there is none.
    pub fn name(&self) -> (&'a str, &'a str) {
        resolved(self.resolver.resolve_element(self.start.name()))
    }

    /// Returns the value of the attribute with this name, whatever its namespace.
    ///
    /// # Errors
    ///
    /// Fails when the attributes are damaged.
    pub fn attribute(&self, name: &str) -> Result<Option<String>, XmlError> {
        for attribute in self.start.attributes().with_checks(false) {
            let attribute = attribute.map_err(quick_xml::Error::from)?;
            if attribute.key.local_name().into_inner() == name {
                let value = attribute.normalized_value(XmlVersion::Implicit1_0)?;
                return Ok(Some(value.into_owned()));
            }
        }
        Ok(None)
    }

    /// Returns all attributes.
    ///
    /// # Errors
    ///
    /// Fails when they are damaged.
    pub fn attributes(&self) -> Result<Vec<Attribute>, XmlError> {
        self.start
            .attributes()
            .map(|attribute| {
                let attribute = attribute.map_err(quick_xml::Error::from)?;
                let (namespace, name) = resolved(self.resolver.resolve_attribute(attribute.key));
                Ok(Attribute {
                    namespace: namespace.to_owned(),
                    name: name.to_owned(),
                    value: attribute
                        .normalized_value(XmlVersion::Implicit1_0)?
                        .into_owned(),
                })
            })
            .collect()
    }
}

/// Shows `visitor` everything in `xml`.
///
/// # Errors
///
/// Fails when the XML is damaged or has no element. The visitor has seen everything before the damage.
pub fn read_xml(xml: &str, visitor: &mut impl Visitor) -> Result<(), XmlError> {
    let mut reader = NsReader::from_str(xml);
    let mut depth = 0_usize;
    let mut is_empty = true;
    loop {
        match reader.read_event()? {
            Event::Start(start) => {
                (depth, is_empty) = (depth + 1, false);
                let resolver = reader.resolver();
                visitor.open(&Element {
                    resolver,
                    start: &start,
                })?;
            }
            Event::Empty(start) => {
                is_empty = false;
                let resolver = reader.resolver();
                visitor.open(&Element {
                    resolver,
                    start: &start,
                })?;
                visitor.close();
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                visitor.close();
            }
            Event::Text(text) => visitor.text(&text.xml10_content()),
            Event::CData(text) => visitor.text(&text.xml10_content()),
            Event::GeneralRef(name) => match name.resolve_char_ref()? {
                Some(letter) => visitor.text(letter.encode_utf8(&mut [0; 4])),
                None => match escape::resolve_predefined_entity(&name) {
                    Some(text) => visitor.text(text),
                    None => visitor.text(&format!("&{};", &*name)),
                },
            },
            Event::Eof => break,
            _ => {}
        }
    }
    if depth > 0 || is_empty {
        return Err(XmlError::Incomplete);
    }
    Ok(())
}

/// Returns XML as text. It is in UTF-8, or in UTF-16 when its first bytes say so.
pub fn decode_xml(content: Vec<u8>) -> String {
    let units = |from: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = content[2..]
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(from)
            .collect();
        String::from_utf16_lossy(&units)
    };
    match content.as_slice() {
        [0xFE, 0xFF, ..] => units(u16::from_be_bytes),
        [0xFF, 0xFE, ..] => units(u16::from_le_bytes),
        _ => String::from_utf8(content)
            .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()),
    }
}

/// Returns a namespace and a name as text. The namespace is empty when there is none.
fn resolved<'a>((namespace, name): (ResolveResult<'a>, LocalName<'a>)) -> (&'a str, &'a str) {
    let namespace = match namespace {
        ResolveResult::Bound(namespace) => namespace.into_inner(),
        ResolveResult::Unbound | ResolveResult::Unknown(_) => "",
    };
    (namespace, name.into_inner())
}

#[cfg(test)]
mod tests {
    //! Tests in which encodings XML can be.

    use super::*;

    /// The same XML in all encodings.
    mod given_xml_in_any_encoding {
        use super::*;

        #[test]
        fn when_it_is_decoded_then_it_is_the_same() {
            let xml = "<a>Müller</a>";
            let units = |mark: [u8; 2], to: fn(u16) -> [u8; 2]| {
                let mut content = mark.to_vec();
                content.extend(xml.encode_utf16().flat_map(to));
                content
            };

            assert_eq!(decode_xml(xml.into()), xml);
            assert_eq!(decode_xml(units([0xFE, 0xFF], u16::to_be_bytes)), xml);
            assert_eq!(decode_xml(units([0xFF, 0xFE], u16::to_le_bytes)), xml);
        }
    }
}
