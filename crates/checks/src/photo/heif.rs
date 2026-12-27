//! Takes the parts that don't belong to the picture out of HEIC and AVIF files, which phones write.
//!
//! Such a file consists of boxes, which have a length, a kind and a content. One of them lists the items of
//! the file, such as pictures and the data of the camera, and another one says where each item is.

use std::collections::HashMap;

use super::container::{ImageCut, Parts};
use crate::report::Gap;
use crate::xml::decode_xml;

/// The kinds of files with this format, for images and for series of them.
const BRANDS: [&[u8; 4]; 11] = [
    b"mif1", b"mif2", b"msf1", b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"avif",
    b"avis",
];

/// The kinds of boxes that belong to an image. Others hold something else, such as a video.
const IMAGE_BOXES: [&[u8]; 6] = [b"ftyp", b"meta", b"mdat", b"free", b"skip", b"wide"];

/// How the content of an XMP list calls itself.
const XMP: &[u8] = b"application/rdf+xml";

/// Returns whether a file that starts like this is a HEIC or AVIF file.
pub fn is_heif(start: &[u8]) -> bool {
    let Some((kinds, _)) = read_box(start).filter(|(first, _)| first.kind == b"ftyp") else {
        return false;
    };
    // A number stands between the main kind and the others, which looks like none of them
    kinds
        .content
        .as_chunks()
        .0
        .iter()
        .any(|kind| BRANDS.contains(&kind))
}

/// Reads the parts of a HEIC or AVIF file.
///
/// # Errors
///
/// Fails when the file ends before the list of its items or the list is damaged.
pub fn read_heif(content: &[u8]) -> Result<Parts, ImageCut> {
    let mut parts = Parts::default();
    let mut rest = content;
    let mut list = None;
    while let Some((found, after)) = read_box(rest) {
        if found.kind == b"meta" {
            list = list.or(Some(found.content));
        } else if !IMAGE_BOXES.contains(&found.kind) {
            parts.gaps.push(Gap::DataBehindImage);
        }
        rest = after;
    }
    let items = list.and_then(read_items).ok_or(ImageCut)?;
    if items.have_preview {
        parts.gaps.push(Gap::Preview);
    }

    // A hostile file could name the same data very often
    let mut budget = content.len();
    for item in &items.items {
        let data = items
            .places
            .get(&item.number)
            .filter(|_| !item.is_encrypted)
            .and_then(|places| places.read(content, items.data, &mut budget));
        match (item.kind, data) {
            (_, None) => parts.gaps.push(Gap::UnreadableProperties),
            (ItemKind::Xmp, Some(data)) => parts.xmp.push(decode_xml(data)),
            (ItemKind::Exif, Some(data)) => match skip_to_exif(&data) {
                Some(exif) => parts.exif.push(exif.to_vec()),
                None => parts.gaps.push(Gap::UnreadableProperties),
            },
        }
    }
    Ok(parts)
}

/// Returns the data of a camera without the length in front of it, which says how much else comes before it.
fn skip_to_exif(data: &[u8]) -> Option<&[u8]> {
    let mut rest = Bytes(data);
    let skipped = rest.number(4)?;
    rest.take(skipped)?;
    Some(rest.0)
}

/// A part of a file with a kind.
struct FileBox<'a> {
    /// Its kind, which has four letters.
    kind: &'a [u8],
    /// Its content.
    content: &'a [u8],
}

/// Reads the box at the start of `data` and returns it with what comes after it. Returns `None` at the end or
/// when the box is cut off.
fn read_box(data: &[u8]) -> Option<(FileBox<'_>, &[u8])> {
    let mut rest = Bytes(data);
    let length = rest.number(4)?;
    let kind = rest.take(4)?;
    let length = match length {
        // It goes on until the end
        0 => data.len(),
        // A longer number follows
        1 => rest.number(8)?,
        length => length,
    };
    let header = data.len() - rest.0.len();
    let content = rest.take(length.checked_sub(header)?)?;
    Some((FileBox { kind, content }, rest.0))
}

/// What an item with data about the image is.
#[derive(Clone, Copy)]
enum ItemKind {
    /// Data in the format of cameras.
    Exif,
    /// A list of properties in XML.
    Xmp,
}

/// An item with data about the image.
struct Item {
    /// Its number.
    number: usize,
    /// What it is.
    kind: ItemKind,
    /// Whether it is encrypted or packed in a way that isn't read.
    is_encrypted: bool,
}

/// The items of a file.
struct Items<'a> {
    /// Those with data about the image.
    items: Vec<Item>,
    /// Where the data of each item is, by its number.
    places: HashMap<usize, Places>,
    /// Data of small items.
    data: &'a [u8],
    /// Whether there is a small preview of the image.
    have_preview: bool,
}

/// Reads the list of items. Returns `None` when it is damaged.
fn read_items(list: &[u8]) -> Option<Items<'_>> {
    let mut items = Items {
        items: Vec::new(),
        places: HashMap::new(),
        data: &[],
        have_preview: false,
    };
    // The version and settings of the list come first
    let mut rest = list.get(4..)?;
    while !rest.is_empty() {
        let (found, after) = read_box(rest)?;
        match found.kind {
            b"iinf" => items.items = read_kinds(found.content)?,
            b"iloc" => items.places = read_places(found.content)?,
            b"idat" => items.data = found.content,
            b"iref" => items.have_preview = has_preview(found.content)?,
            _ => {}
        }
        rest = after;
    }
    Some(items)
}

/// Returns whether one item is the preview of another. Returns `None` when the list is damaged.
fn has_preview(list: &[u8]) -> Option<bool> {
    let mut rest = list.get(4..)?;
    while !rest.is_empty() {
        let (found, after) = read_box(rest)?;
        if found.kind == b"thmb" {
            return Some(true);
        }
        rest = after;
    }
    Some(false)
}

/// Reads which items hold data about the image. Returns `None` when the list is damaged.
fn read_kinds(list: &[u8]) -> Option<Vec<Item>> {
    let mut rest = Bytes(list);
    let version = rest.version()?;
    rest.number(if version == 0 { 2 } else { 4 })?;
    let mut rest = rest.0;
    let mut items = Vec::new();
    while !rest.is_empty() {
        let (found, after) = read_box(rest)?;
        if found.kind == b"infe" {
            items.extend(read_kind(found.content)?);
        }
        rest = after;
    }
    Some(items)
}

/// Reads what an item is, and returns no item when it holds something else, such as a picture. Returns
/// `None` when the entry is damaged.
fn read_kind(entry: &[u8]) -> Option<Option<Item>> {
    let mut rest = Bytes(entry);
    let version = rest.version()?;
    if version < 2 {
        // These were never used for images
        return Some(None);
    }
    let number = rest.number(if version == 2 { 2 } else { 4 })?;
    let protection = rest.number(2)?;
    let kind = rest.take(4)?;
    // A name, the kind of the content and how it is packed follow
    let mut texts = rest.0.split(|byte| *byte == 0).skip(1);
    let (kind, is_packed) = match kind {
        b"Exif" => (ItemKind::Exif, false),
        b"mime" if texts.next() == Some(XMP) => (
            ItemKind::Xmp,
            texts.next().is_some_and(|packing| !packing.is_empty()),
        ),
        _ => return Some(None),
    };
    Some(Some(Item {
        number,
        kind,
        is_encrypted: protection != 0 || is_packed,
    }))
}

/// Where the data of an item is.
struct Places {
    /// Whether it is in the list of items instead of anywhere in the file.
    are_in_list: bool,
    /// The start and length of each part. A length of zero goes on until the end.
    parts: Vec<(usize, usize)>,
}

impl Places {
    /// Returns the data. Takes its length from `budget`. Returns `None` when a part is outside of the file or
    /// the budget is used up.
    fn read(&self, file: &[u8], list: &[u8], budget: &mut usize) -> Option<Vec<u8>> {
        let source = if self.are_in_list { list } else { file };
        let mut data = Vec::new();
        for (start, length) in &self.parts {
            let part = source.get(*start..)?;
            let part = match length {
                0 => part,
                length => part.get(..*length)?,
            };
            *budget = budget.checked_sub(part.len())?;
            data.extend(part);
        }
        Some(data)
    }
}

/// Reads where the data of each item is, by the number of the item. Returns `None` when the list is damaged.
fn read_places(list: &[u8]) -> Option<HashMap<usize, Places>> {
    let mut places = HashMap::new();
    // The parts of a hostile list could take no bytes, and be very many
    let mut most_parts = list.len();
    let mut rest = Bytes(list);
    let version = rest.version()?;
    let sizes = rest.number(2)?;
    let size = |place: u32| (sizes >> place) & 0xF;
    let size_of_index = if version == 0 { 0 } else { size(0) };
    let size_of_number = if version < 2 { 2 } else { 4 };
    let count = rest.number(size_of_number)?;
    for _ in 0..count {
        let number = rest.number(size_of_number)?;
        let method = if version == 0 {
            0
        } else {
            rest.number(2)? & 0xF
        };
        let other_file = rest.number(2)?;
        let base = rest.number(size(4))?;
        let count = rest.number(2)?;
        most_parts = most_parts.checked_sub(count)?;
        let mut parts = Vec::new();
        for _ in 0..count {
            rest.take(size_of_index)?;
            let start = base.checked_add(rest.number(size(12))?)?;
            parts.push((start, rest.number(size(8))?));
        }
        // Data can also be in another item or in another file, which images don't do
        if method < 2 && other_file == 0 {
            let are_in_list = method == 1;
            places.insert(number, Places { are_in_list, parts });
        }
    }
    Some(places)
}

/// Bytes that are read from the start.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    /// Takes this many bytes, or returns `None` when there are fewer.
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    /// Takes a number with this many bytes. One without bytes is zero.
    fn number(&mut self, size: usize) -> Option<usize> {
        self.take(size)?.iter().try_fold(0_usize, |number, byte| {
            number.checked_mul(256)?.checked_add(usize::from(*byte))
        })
    }

    /// Takes the version of a box and the settings after it.
    fn version(&mut self) -> Option<usize> {
        let version = self.number(1)?;
        self.take(3)?;
        Some(version)
    }
}
