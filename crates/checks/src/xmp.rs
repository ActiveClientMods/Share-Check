//! Reads XMP, a list of properties in XML that many file formats can hold.

use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{LocalName, ResolveResult};
use quick_xml::{XmlVersion, escape};
use thiserror::Error;

/// The namespace of the elements that hold the properties together.
const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";

/// The elements of [`RDF`] that hold the values of one property.
const LISTS: [&str; 4] = ["Seq", "Bag", "Alt", "li"];

/// One property.
#[derive(Debug, PartialEq, Eq)]
pub struct XmpProperty {
    /// The address that stands for the vocabulary its name is from.
    pub namespace: String,
    /// Its name, such as `creator`.
    pub name: String,
    /// Its value. Several ones have a comma between them.
    pub value: String,
}

/// Why properties could not be read.
#[derive(Debug, Error)]
pub enum XmpError {
    /// It breaks the rules of XML.
    #[error("the properties are no valid XML")]
    Xml(#[from] quick_xml::Error),
    /// It ends too early or holds something else.
    #[error("the properties are not complete")]
    Incomplete,
}

/// Reads the properties in `packet` and adds them to `properties`. Those with parts of their own, such as
/// a history, are left out.
///
/// # Errors
///
/// Fails when the packet is damaged. The properties before the damage are added.
pub fn read_xmp(packet: &str, properties: &mut Vec<XmpProperty>) -> Result<(), XmpError> {
    let mut reader = NsReader::from_str(packet);
    let mut state = State {
        properties,
        open: Vec::new(),
        text: String::new(),
        values: Vec::new(),
        has_properties: false,
    };
    loop {
        match reader.read_event()? {
            Event::Start(element) => state.open(&reader, &element)?,
            Event::Empty(element) => {
                state.open(&reader, &element)?;
                state.close();
            }
            Event::End(_) => state.close(),
            Event::Text(text) => state.text.push_str(&text.xml10_content()),
            Event::CData(text) => state.text.push_str(&text.xml10_content()),
            Event::GeneralRef(name) => match name.resolve_char_ref()? {
                Some(letter) => state.text.push(letter),
                None => match escape::resolve_predefined_entity(&name) {
                    Some(text) => state.text.push_str(text),
                    None => state.text.push_str(&format!("&{};", &*name)),
                },
            },
            Event::Eof => break,
            _ => {}
        }
    }
    if state.open.is_empty() && state.has_properties {
        Ok(())
    } else {
        Err(XmpError::Incomplete)
    }
}

/// What an element is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The element around everything.
    Root,
    /// A list of properties.
    Properties,
    /// A property.
    Property,
    /// One or more values of a property.
    Values,
    /// Something that is not read.
    Other,
}

/// An element that was opened and not closed yet.
struct Element {
    /// What it is for.
    role: Role,
    /// Its namespace.
    namespace: String,
    /// Its name.
    name: String,
}

/// What was read so far.
struct State<'a> {
    /// The finished properties.
    properties: &'a mut Vec<XmpProperty>,
    /// The open elements, with the outermost first.
    open: Vec<Element>,
    /// The text since the last element.
    text: String,
    /// The values of the open property.
    values: Vec<String>,
    /// Whether there was an element for properties.
    has_properties: bool,
}

impl State<'_> {
    /// Notes that `element` starts.
    ///
    /// # Errors
    ///
    /// Fails when its attributes are damaged.
    fn open(&mut self, reader: &NsReader<&[u8]>, element: &BytesStart<'_>) -> Result<(), XmpError> {
        self.text.clear();
        let (namespace, name) = resolved(reader.resolver().resolve_element(element.name()));
        let parent = self.open.last().map(|parent| parent.role);
        let role = match (parent, name.as_str()) {
            (_, "RDF") if namespace == RDF => Role::Root,
            (Some(Role::Root), "Description") if namespace == RDF => Role::Properties,
            (Some(Role::Properties), _) => Role::Property,
            (Some(Role::Property | Role::Values), name)
                if namespace == RDF && LISTS.contains(&name) =>
            {
                Role::Values
            }
            _ => Role::Other,
        };
        self.has_properties |= role == Role::Root;
        if role == Role::Properties {
            self.read_attributes(reader, element)?;
        }
        self.open.push(Element {
            role,
            namespace,
            name,
        });
        Ok(())
    }

    /// Reads the properties that are written as attributes, which is the short form.
    ///
    /// # Errors
    ///
    /// Fails when the attributes are damaged.
    fn read_attributes(
        &mut self,
        reader: &NsReader<&[u8]>,
        element: &BytesStart<'_>,
    ) -> Result<(), XmpError> {
        for attribute in element.attributes() {
            let attribute = attribute.map_err(quick_xml::Error::from)?;
            let (namespace, name) = resolved(reader.resolver().resolve_attribute(attribute.key));
            if namespace.is_empty() || namespace == RDF {
                continue;
            }
            self.properties.push(XmpProperty {
                namespace,
                name,
                value: attribute
                    .normalized_value(XmlVersion::Implicit1_0)?
                    .into_owned(),
            });
        }
        Ok(())
    }

    /// Notes that the innermost element ends.
    fn close(&mut self) {
        let text = std::mem::take(&mut self.text);
        let Some(element) = self.open.pop() else {
            return;
        };
        if matches!(element.role, Role::Property | Role::Values) {
            let value = text.trim();
            // The same text can be there once for each language
            if !value.is_empty() && !self.values.iter().any(|known| known == value) {
                self.values.push(value.to_owned());
            }
        }
        if element.role == Role::Property && !self.values.is_empty() {
            self.properties.push(XmpProperty {
                namespace: element.namespace,
                name: element.name,
                value: std::mem::take(&mut self.values).join(", "),
            });
        }
    }
}

/// Returns a namespace and a name as text. The namespace is empty when there is none.
fn resolved((namespace, name): (ResolveResult<'_>, LocalName<'_>)) -> (String, String) {
    let namespace = match namespace {
        ResolveResult::Bound(namespace) => namespace.into_inner().to_owned(),
        ResolveResult::Unbound | ResolveResult::Unknown(_) => String::new(),
    };
    (namespace, name.into_inner().to_owned())
}

#[cfg(test)]
mod tests {
    //! Tests that properties are read in all the forms that programs write.

    use super::*;

    /// The namespace of the properties in these tests.
    const NAMESPACE: &str = "http://example.com/";

    /// Returns a packet with this start of the description and this content.
    fn packet(attributes: &str, content: &str) -> String {
        format!(
            "<?xpacket begin='' id='W5M0'?><x:xmpmeta xmlns:x='adobe:ns:meta/'>\
             <rdf:RDF xmlns:rdf='{RDF}' xmlns:e='{NAMESPACE}'>\
             <rdf:Description rdf:about='' {attributes}>{content}</rdf:Description>\
             </rdf:RDF></x:xmpmeta><?xpacket end='w'?>"
        )
    }

    /// Reads `packet` and returns names and values, and whether all of it could be read.
    fn read(packet: &str) -> (Vec<(String, String)>, bool) {
        let mut properties = Vec::new();
        let is_complete = read_xmp(packet, &mut properties).is_ok();
        let pairs = properties
            .into_iter()
            .filter(|property| property.namespace == NAMESPACE)
            .map(|property| (property.name, property.value))
            .collect();
        (pairs, is_complete)
    }

    /// Returns a name and a value as they are read.
    fn pair(name: &str, value: &str) -> (String, String) {
        (name.to_owned(), value.to_owned())
    }

    /// Packets without damage.
    mod given_a_property {
        use super::*;

        #[test]
        fn when_it_is_an_element_then_its_text_is_read() {
            let packet = packet("", "<e:tool>M&#252;ller &amp; <![CDATA[<Co>]]></e:tool>");

            assert_eq!(read(&packet), (vec![pair("tool", "Müller & <Co>")], true));
        }

        #[test]
        fn when_it_is_an_attribute_then_its_value_is_read() {
            let packet = packet("e:tool='M&#252;ller &amp; Co'", "");

            assert_eq!(read(&packet), (vec![pair("tool", "Müller & Co")], true));
        }

        #[test]
        fn when_it_has_several_values_then_each_is_read_once() {
            let packet = packet(
                "",
                "<e:by> <rdf:Seq> <rdf:li>Erika</rdf:li> <rdf:li>Max</rdf:li> <rdf:li>Erika</rdf:li> </rdf:Seq> </e:by>",
            );

            assert_eq!(read(&packet), (vec![pair("by", "Erika, Max")], true));
        }

        #[test]
        fn when_it_has_parts_of_its_own_then_it_is_left_out() {
            let packet = packet(
                "",
                "<e:past><rdf:Seq><rdf:li rdf:parseType='Resource'><e:when>now</e:when></rdf:li></rdf:Seq></e:past><e:tool>Pen</e:tool>",
            );

            assert_eq!(read(&packet), (vec![pair("tool", "Pen")], true));
        }
    }

    /// Packets that are cut off or hold something else.
    mod given_a_damaged_packet {
        use super::*;

        #[test]
        fn when_it_ends_too_early_then_the_start_is_read_and_it_says_so() {
            let whole = packet("", "<e:tool>Pen</e:tool><e:by>Erika</e:by>");
            let cut = &whole[..whole.find("Erika").unwrap()];

            assert_eq!(read(cut), (vec![pair("tool", "Pen")], false));
        }

        #[test]
        fn when_there_are_no_properties_then_it_says_so() {
            for text in ["", "P\0r\0o\0p\0", "<html></html>"] {
                assert_eq!(read(text), (vec![], false));
            }
        }
    }
}
