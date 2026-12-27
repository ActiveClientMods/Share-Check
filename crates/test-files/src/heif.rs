//! Builds HEIC files, as phones write them. They hold no picture that could be shown.

/// A HEIC file.
#[derive(Default)]
pub struct Heif {
    /// The items: their kind, the texts after their name, and their data.
    items: Vec<(&'static [u8; 4], &'static [u8], Vec<u8>)>,
    /// Whether the data is in the list of items.
    is_data_in_list: bool,
    /// Whether it has a small preview.
    has_preview: bool,
    /// What comes after the picture: the kinds and contents of boxes.
    behind: Vec<(&'static [u8; 4], Vec<u8>)>,
}

impl Heif {
    /// Adds the data of a camera.
    #[must_use]
    pub fn exif(self, data: &[u8]) -> Self {
        let start = b"\x00\x00\x00\x06Exif\0\0".as_slice();
        self.item(b"Exif", b"", &[start, data].concat())
    }

    /// Adds properties in XML.
    #[must_use]
    pub fn xmp(self, xml: &str) -> Self {
        self.item(b"mime", b"application/rdf+xml\0\0", xml.as_bytes())
    }

    /// Adds an item with its kind, the texts that follow its name, and its data.
    #[must_use]
    pub fn item(mut self, kind: &'static [u8; 4], texts: &'static [u8], data: &[u8]) -> Self {
        self.items.push((kind, texts, data.to_vec()));
        self
    }

    /// Puts the data of all items into their list, instead of behind the picture.
    #[must_use]
    pub fn with_data_in_list(mut self) -> Self {
        self.is_data_in_list = true;
        self
    }

    /// Adds a small preview.
    #[must_use]
    pub fn with_preview(mut self) -> Self {
        self.has_preview = true;
        self
    }

    /// Adds a box after the picture.
    #[must_use]
    pub fn behind(mut self, kind: &'static [u8; 4], content: &[u8]) -> Self {
        self.behind.push((kind, content.to_vec()));
        self
    }

    /// Returns the bytes of the file.
    #[must_use]
    pub fn build(mut self) -> Vec<u8> {
        self.items.insert(0, (b"hvc1", b"", b"picture".to_vec()));
        let kinds = file_box(b"ftyp", &[b"heic\0\0\0\0mif1heic"]);
        // The place of the data depends on the length of the list, which is the same for any place
        let list = self.list(0);
        let start = if self.is_data_in_list {
            0
        } else {
            kinds.len() + list.len() + 8
        };
        let list = self.list(start);
        let mut file = [kinds, list].concat();
        if !self.is_data_in_list {
            file.extend(file_box(b"mdat", &[&self.data()]));
        }
        for (kind, content) in &self.behind {
            file.extend(file_box(kind, &[content]));
        }
        file
    }

    /// Returns the data of all items, one after the other.
    fn data(&self) -> Vec<u8> {
        self.items
            .iter()
            .flat_map(|(_, _, data)| data.clone())
            .collect()
    }

    /// Returns the list of items, whose data begins at `start`.
    fn list(&self, mut start: usize) -> Vec<u8> {
        let mut kinds = [&[0; 4], number(self.items.len(), 2).as_slice()].concat();
        // Four bytes for starts and lengths, and none for others
        let mut places = [b"\x01\0\0\0\x44\0".as_slice(), &number(self.items.len(), 2)].concat();
        for ((kind, texts, data), id) in self.items.iter().zip(1..) {
            let entry: [&[u8]; 6] = [b"\x02\0\0\0", &number(id, 2), b"\0\0", *kind, b"\0", texts];
            kinds.extend(file_box(b"infe", &entry));
            places.extend(number(id, 2));
            places.extend([0, u8::from(self.is_data_in_list), 0, 0, 0, 1]);
            places.extend(number(start, 4));
            places.extend(number(data.len(), 4));
            start += data.len();
        }
        let mut list = [file_box(b"iinf", &[&kinds]), file_box(b"iloc", &[&places])].concat();
        if self.is_data_in_list {
            list.extend(file_box(b"idat", &[&self.data()]));
        }
        if self.has_preview {
            let link = file_box(b"thmb", &[b"\0\x02\0\x01\0\x01"]);
            list.extend(file_box(b"iref", &[&[0; 4], &link]));
        }
        file_box(b"meta", &[&[0; 4], &list])
    }
}

/// Returns a box with this kind and content.
fn file_box(kind: &[u8; 4], content: &[&[u8]]) -> Vec<u8> {
    let content = content.concat();
    [number(content.len() + 8, 4).as_slice(), kind, &content].concat()
}

/// Returns a number as this many bytes.
fn number(value: usize, size: usize) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    bytes[bytes.len() - size..].to_vec()
}
