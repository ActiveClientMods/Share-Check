//! Builds image files. They hold no picture that could be shown, as no check looks at it.

use std::io::{Cursor, Write};

use exif::experimental::Writer;
use exif::{Field, In, Rational, Tag, Value};
use flate2::Compression;
use flate2::write::ZlibEncoder;

/// Returns a field with a text, as cameras write it.
#[must_use]
pub fn text(tag: Tag, value: &str) -> Field {
    field(tag, Value::Ascii(vec![value.as_bytes().to_vec()]))
}

/// Returns a field about the picture itself.
#[must_use]
pub fn field(tag: Tag, value: Value) -> Field {
    Field {
        tag,
        ifd_num: In::PRIMARY,
        value,
    }
}

/// Degrees, minutes and seconds with the letter of a direction.
pub type Angle<'a> = ([u32; 3], &'a str);

/// Returns the fields that say where a photo was taken.
#[must_use]
pub fn location(latitude: Angle<'_>, longitude: Angle<'_>) -> [Field; 4] {
    let angle =
        |parts: [u32; 3]| Value::Rational(parts.map(|num| Rational { num, denom: 1 }).to_vec());
    [
        text(Tag::GPSLatitudeRef, latitude.1),
        field(Tag::GPSLatitude, angle(latitude.0)),
        text(Tag::GPSLongitudeRef, longitude.1),
        field(Tag::GPSLongitude, angle(longitude.0)),
    ]
}

/// Returns the data of a camera with these fields.
///
/// # Panics
///
/// Panics when a field makes no sense.
#[must_use]
#[expect(clippy::expect_used, reason = "memory can always be written to")]
pub fn camera_data(fields: &[Field]) -> Vec<u8> {
    let mut writer = Writer::new();
    for field in fields {
        writer.push_field(field);
    }
    let mut data = Cursor::new(Vec::new());
    writer
        .write(&mut data, true)
        .expect("the fields make sense");
    data.into_inner()
}

/// A JPEG file.
#[derive(Default)]
pub struct Jpeg {
    /// What a camera wrote.
    fields: Vec<Field>,
    /// The segments in front of the picture: their kind and content.
    segments: Vec<(u8, Vec<u8>)>,
    /// What comes after the end of the picture.
    behind: Vec<u8>,
}

impl Jpeg {
    /// Adds something that a camera wrote.
    #[must_use]
    pub fn field(mut self, field: Field) -> Self {
        self.fields.push(field);
        self
    }

    /// Adds where the photo was taken.
    #[must_use]
    pub fn location(self, latitude: Angle<'_>, longitude: Angle<'_>) -> Self {
        location(latitude, longitude)
            .into_iter()
            .fold(self, Self::field)
    }

    /// Adds a segment, such as 0xFE for a remark.
    #[must_use]
    pub fn segment(mut self, kind: u8, content: &[u8]) -> Self {
        self.segments.push((kind, content.to_vec()));
        self
    }

    /// Adds properties in XML.
    #[must_use]
    pub fn xmp(self, xml: &str) -> Self {
        let content = [b"http://ns.adobe.com/xap/1.0/\0", xml.as_bytes()].concat();
        self.segment(0xE1, &content)
    }

    /// Adds data after the end of the picture.
    #[must_use]
    pub fn behind(mut self, content: &[u8]) -> Self {
        self.behind = content.to_vec();
        self
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(mut self) -> Vec<u8> {
        if !self.fields.is_empty() {
            let content = [b"Exif\0\0".as_slice(), &camera_data(&self.fields)].concat();
            self.segments.insert(0, (0xE1, content));
        }
        let mut file = b"\xFF\xD8".to_vec();
        for (kind, content) in self.segments {
            let length = u16::try_from(content.len() + 2).unwrap_or(u16::MAX);
            file.extend([0xFF, kind]);
            file.extend(length.to_be_bytes());
            file.extend(content);
        }
        // Two scans, as photos from the web often have, with bytes that only look like an end
        for _ in 0..2 {
            file.extend(b"\xFF\xDA\x00\x03\x01invented\xFF\x00\xFF\xD0picture");
        }
        file.extend(b"\xFF\xD9");
        file.extend(self.behind);
        file
    }
}

/// A PNG file.
#[derive(Default)]
pub struct Png {
    /// The chunks: their kind and content.
    chunks: Vec<(&'static [u8; 4], Vec<u8>)>,
}

impl Png {
    /// Adds a chunk.
    #[must_use]
    pub fn chunk(mut self, kind: &'static [u8; 4], content: &[u8]) -> Self {
        self.chunks.push((kind, content.to_vec()));
        self
    }

    /// Adds a text.
    #[must_use]
    pub fn text(self, name: &str, value: &str) -> Self {
        self.chunk(b"tEXt", format!("{name}\0{value}").as_bytes())
    }

    /// Adds a packed text.
    ///
    /// # Panics
    ///
    /// Panics when there is not enough memory.
    #[must_use]
    #[expect(clippy::expect_used, reason = "memory can always be written to")]
    pub fn packed_text(self, name: &str, value: &str) -> Self {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(value.as_bytes())
            .expect("there is enough memory");
        let packed = encoder.finish().expect("there is enough memory");
        self.chunk(
            b"zTXt",
            &[name.as_bytes(), b"\0\0", packed.as_slice()].concat(),
        )
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(mut self) -> Vec<u8> {
        self.chunks.insert(0, (b"IDAT", b"invented".to_vec()));
        self.chunks.push((b"IEND", Vec::new()));
        let mut file = b"\x89PNG\r\n\x1A\n".to_vec();
        for (kind, content) in self.chunks {
            file.extend(
                u32::try_from(content.len())
                    .unwrap_or(u32::MAX)
                    .to_be_bytes(),
            );
            file.extend(kind);
            file.extend(content);
            // No reader of the checks looks at the checksum
            file.extend([0; 4]);
        }
        file
    }
}
