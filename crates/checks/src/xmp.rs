//! Reads XMP, a list of properties in XML that many file formats can hold.

use crate::xml::{Element, Visitor, XmlError, read_xml};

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

/// Reads the properties in `packet` and adds them to `properties`. Those with parts of their own, such as
/// a history, are left out.
///
/// # Errors
///
/// Fails when the packet is damaged. The properties before the damage are added.
pub fn read_xmp(packet: &str, properties: &mut Vec<XmpProperty>) -> Result<(), XmlError> {
    let mut state = State {
        properties,
        open: Vec::new(),
        text: String::new(),
        values: Vec::new(),
        has_properties: false,
    };
    read_xml(packet, &mut state)?;
    if state.has_properties {
        Ok(())
    } else {
        Err(XmlError::Incomplete)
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
struct Property {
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
    open: Vec<Property>,
    /// The text since the last element.
    text: String,
    /// The values of the open property.
    values: Vec<String>,
    /// Whether there was an element for properties.
    has_properties: bool,
}

impl Visitor for State<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        self.text.clear();
        let (namespace, name) = element.name();
        let parent = self.open.last().map(|parent| parent.role);
        let role = match (parent, name) {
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
            // The short form writes properties as attributes
            let attributes = element.attributes()?.into_iter();
            self.properties.extend(
                attributes
                    .filter(|attribute| !["", RDF].contains(&attribute.namespace.as_str()))
                    .map(|attribute| XmpProperty {
                        namespace: attribute.namespace,
                        name: attribute.name,
                        value: attribute.value,
                    }),
            );
        }
        self.open.push(Property {
            role,
            namespace: namespace.to_owned(),
            name: name.to_owned(),
        });
        Ok(())
    }

    fn text(&mut self, text: &str) {
        self.text.push_str(text);
    }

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
