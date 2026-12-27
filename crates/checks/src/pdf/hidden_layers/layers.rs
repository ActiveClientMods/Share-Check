//! Which layers a document has, and which of them are switched off.

use std::collections::{HashMap, HashSet};

use hayro_syntax::object::{
    Array, Dict, Name, Object, ObjectIdentifier, Stream, String as PdfString,
};
use hayro_syntax::page::Page;

use crate::pdf::PdfDocument;
use crate::pdf::text::read_text;

/// The layers of a document.
pub struct Layers {
    /// The names of the layers that are switched off when the document is opened.
    hidden: HashMap<ObjectIdentifier, Option<String>>,
    /// Whether something is shown only while a layer is switched off, or by another rule.
    have_rules: bool,
}

impl Layers {
    /// Reads the layers of `document`, or returns `None` when it has none.
    pub fn of(document: &PdfDocument) -> Option<Self> {
        let list = document.catalog()?.get::<Dict<'_>>(b"OCProperties")?;
        let start = list.get::<Dict<'_>>(b"D").unwrap_or_default();

        let mut hidden = HashSet::new();
        if is_name(&start, b"BaseState", b"OFF") {
            hidden.extend(numbers(&list, b"OCGs"));
        }
        for shown in numbers(&start, b"ON") {
            hidden.remove(&shown);
        }
        hidden.extend(numbers(&start, b"OFF"));

        let xref = document.pdf().xref();
        let name = |layer| {
            let name = xref.get::<Dict<'_>>(layer)?.get::<PdfString<'_>>(b"Name")?;
            read_text(name.as_bytes())
        };
        Some(Self {
            hidden: hidden
                .into_iter()
                .map(|layer| (layer, name(layer)))
                .collect(),
            have_rules: document.pdf().objects().into_iter().any(is_rule),
        })
    }

    /// Returns whether any layer is switched off.
    pub fn are_any_hidden(&self) -> bool {
        !self.hidden.is_empty()
    }

    /// Returns whether something is shown by a rule that this check doesn't follow.
    pub fn have_rules(&self) -> bool {
        self.have_rules
    }

    /// Returns the names of the hidden layers that `page` uses, in the order of the alphabet.
    pub fn hidden_on(&self, page: &Page<'_>) -> Vec<String> {
        let mut layers = HashSet::new();
        let resources = page.resources();
        self.add_named(&resources.properties, &mut layers);

        // A group can have layers of its own, and can hold itself
        let mut seen = HashSet::new();
        let mut lists = vec![resources.x_objects.clone()];
        while let Some(list) = lists.pop() {
            for name in list.keys() {
                let Some(object) = list.get::<Stream<'_>>(&*name) else {
                    continue;
                };
                if !seen.insert(object.obj_id()) {
                    continue;
                }
                self.add_entry(object.dict(), b"OC", &mut layers);
                if let Some(resources) = object.dict().get::<Dict<'_>>(b"Resources") {
                    let properties = resources.get(b"Properties").unwrap_or_default();
                    self.add_named(&properties, &mut layers);
                    lists.extend(resources.get::<Dict<'_>>(b"XObject"));
                }
            }
        }
        let mut names: Vec<String> = layers
            .iter()
            .filter_map(|layer| self.hidden.get(layer)?.clone())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Adds the hidden layers among all entries of `list`.
    fn add_named(&self, list: &Dict<'_>, layers: &mut HashSet<ObjectIdentifier>) {
        for name in list.keys() {
            self.add_entry(list, &name, layers);
        }
    }

    /// Adds the hidden layers behind the entry `key`, which is a layer or a group of layers.
    fn add_entry(&self, dict: &Dict<'_>, key: &[u8], layers: &mut HashSet<ObjectIdentifier>) {
        let group = dict.get::<Dict<'_>>(key).unwrap_or_default();
        let members = numbers(&group, b"OCGs").into_iter();
        let single = group.get_ref(b"OCGs").map(ObjectIdentifier::from);
        let own = dict.get_ref(key).map(ObjectIdentifier::from);
        let all = members.chain(single).chain(own);
        layers.extend(all.filter(|layer| self.hidden.contains_key(layer)));
    }
}

/// Returns the numbers of the objects that a list names.
fn numbers(dict: &Dict<'_>, key: &[u8]) -> Vec<ObjectIdentifier> {
    let Some(list) = dict.get::<Array<'_>>(key) else {
        return Vec::new();
    };
    list.raw_iter()
        .filter_map(|item| Some(item.as_obj_ref()?.into()))
        .collect()
}

/// Returns whether the entry `key` is the name `value`.
fn is_name(dict: &Dict<'_>, key: &[u8], value: &[u8]) -> bool {
    dict.get::<Name<'_>>(key)
        .is_some_and(|name| &*name == value)
}

/// Returns whether an object shows something by a rule other than that its layers are switched on.
fn is_rule(object: Object<'_>) -> bool {
    let Object::Dict(dict) = object else {
        return false;
    };
    is_name(&dict, b"Type", b"OCMD")
        && (is_name(&dict, b"P", b"AllOff")
            || is_name(&dict, b"P", b"AnyOff")
            || dict.contains_key(b"VE"))
}
