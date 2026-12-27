//! Takes the parts that don't belong to the picture out of JPEG and PNG files. HEIC files have their own reader.

use std::io::Read;

use flate2::read::ZlibDecoder;
use thiserror::Error;

use crate::report::Gap;
use crate::xml::decode_xml;

/// The first bytes of a JPEG file.
pub const JPEG_START: &[u8] = b"\xFF\xD8\xFF";

/// The first bytes of a PNG file.
pub const PNG_START: &[u8] = b"\x89PNG\r\n\x1A\n";

/// The most bytes that a text in a PNG file may unpack to.
const LONGEST_TEXT: u64 = 10 * 1024 * 1024;

/// The name under which PNG files hold XMP.
const XMP_KEYWORD: &str = "XML:com.adobe.xmp";

/// Why an image could not be read.
#[derive(Debug, Error)]
#[error("the image ends too early")]
pub struct ImageCut;

/// What an image file holds besides the picture.
#[derive(Default)]
pub struct Parts {
    /// Data in the format of cameras.
    pub exif: Vec<Vec<u8>>,
    /// Lists of properties in XML.
    pub xmp: Vec<String>,
    /// Texts with their names. Those without a name are remarks.
    pub texts: Vec<(String, String)>,
    /// What no check looks at.
    pub gaps: Vec<Gap>,
}

/// Reads the parts of a JPEG file.
///
/// # Errors
///
/// Fails when the file ends before the picture. All the other parts come before it.
pub fn read_jpeg(content: &[u8]) -> Result<Parts, ImageCut> {
    let mut parts = Parts::default();
    let mut has_picture = false;
    match read_segments(content, &mut parts, &mut has_picture) {
        None if !has_picture => Err(ImageCut),
        _ => Ok(parts),
    }
}

/// Reads the segments of a JPEG file one after the other. Returns `None` when the file ends too early.
fn read_segments(content: &[u8], parts: &mut Parts, has_picture: &mut bool) -> Option<()> {
    let mut rest = content.get(2..)?;
    loop {
        rest = rest.strip_prefix(b"\xFF")?;
        // Any number of these may stand in front of a segment
        while let Some(next) = rest.strip_prefix(b"\xFF") {
            rest = next;
        }
        let (&kind, after) = rest.split_first()?;
        if kind == 0xD9 {
            if after.iter().any(|byte| *byte != 0) {
                parts.gaps.push(Gap::DataBehindImage);
            }
            return Some(());
        }
        let length = usize::from(u16::from_be_bytes(*after.first_chunk()?));
        let segment = after.get(2..length)?;
        rest = &after[length..];
        match kind {
            0xE1 => {
                if let Some(exif) = segment.strip_prefix(b"Exif\0\0") {
                    parts.exif.push(exif.to_vec());
                } else if let Some(xmp) = segment.strip_prefix(b"http://ns.adobe.com/xap/1.0/\0") {
                    parts.xmp.push(decode_xml(xmp.to_vec()));
                }
            }
            0xED if segment.windows(6).any(|bytes| bytes == b"8BIM\x04\x04") => {
                parts.gaps.push(Gap::PressData);
            }
            0xFE => parts.texts.push((String::new(), text(segment))),
            0xDA => {
                *has_picture = true;
                let end = rest.windows(2).position(|bytes| {
                    bytes[0] == 0xFF && !matches!(bytes[1], 0x00 | 0xD0..=0xD7 | 0xFF)
                });
                rest = &rest[end?..];
            }
            _ => {}
        }
    }
}

/// Reads the parts of a PNG file.
///
/// # Errors
///
/// Fails when the file ends too early. Texts can come after the picture.
pub fn read_png(content: &[u8]) -> Result<Parts, ImageCut> {
    let mut parts = Parts::default();
    read_chunks(content, &mut parts).ok_or(ImageCut)?;
    Ok(parts)
}

/// Reads the chunks of a PNG file one after the other. Returns `None` when the file ends too early.
fn read_chunks(content: &[u8], parts: &mut Parts) -> Option<()> {
    let mut rest = content.get(PNG_START.len()..)?;
    loop {
        let length = u32::from_be_bytes(*rest.first_chunk()?) as usize;
        let kind = rest.get(4..8)?;
        let data = rest.get(8..)?.get(..length)?;
        // A checksum follows
        rest = rest[8 + length..].get(4..)?;
        match kind {
            b"IEND" => {
                if !rest.is_empty() {
                    parts.gaps.push(Gap::DataBehindImage);
                }
                return Some(());
            }
            b"eXIf" => parts.exif.push(data.to_vec()),
            b"tEXt" | b"zTXt" | b"iTXt" => match read_text(kind, data) {
                Some((name, xmp)) if name == XMP_KEYWORD => parts.xmp.push(xmp),
                // Some programs hide the data of a JPEG file in a text
                Some((name, _)) if name.starts_with("Raw profile type") => {
                    parts.gaps.push(Gap::PressData);
                }
                Some(text) => parts.texts.push(text),
                None => parts.gaps.push(Gap::UnreadableProperties),
            },
            _ => {}
        }
    }
}

/// Returns the name and the text of a chunk, or `None` when it is damaged.
fn read_text(kind: &[u8], data: &[u8]) -> Option<(String, String)> {
    let (name, rest) = split_at_zero(data)?;
    let name = text(name);
    if kind == b"tEXt" {
        return Some((name, text(rest)));
    }
    if kind == b"zTXt" {
        return Some((name, text(&unpack(rest.get(1..)?, LONGEST_TEXT)?)));
    }
    let (is_packed, rest) = rest.split_first()?;
    // The language and the translated name are not needed
    let (_, rest) = split_at_zero(rest.get(1..)?)?;
    let (_, rest) = split_at_zero(rest)?;
    let content = if *is_packed == 1 {
        unpack(rest, LONGEST_TEXT)?
    } else {
        rest.to_vec()
    };
    Some((name, String::from_utf8_lossy(&content).into_owned()))
}

/// Splits data at its first zero, which is in neither part.
fn split_at_zero(data: &[u8]) -> Option<(&[u8], &[u8])> {
    let end = data.iter().position(|byte| *byte == 0)?;
    Some((&data[..end], &data[end + 1..]))
}

/// Unpacks data, or returns `None` when it is damaged or has more than `most` bytes.
pub fn unpack(data: &[u8], most: u64) -> Option<Vec<u8>> {
    let mut content = Vec::new();
    ZlibDecoder::new(data)
        .take(most + 1)
        .read_to_end(&mut content)
        .ok()?;
    (content.len() as u64 <= most).then_some(content)
}

/// Decodes a text. The standards say Latin-1, but many programs write UTF-8.
pub fn text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().copied().map(char::from).collect(),
    }
}
