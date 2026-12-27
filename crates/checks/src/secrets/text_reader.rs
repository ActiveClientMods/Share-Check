//! Reads texts of any size, whatever encoding they have.

use std::io::{self, Read};

/// How many bytes are read at once.
const STEP: usize = 64 * 1024;

/// How a text is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// With a byte for each common letter. Other encodings of this kind are read as if they were UTF-8, as
    /// everything that is searched for is the same in them.
    Utf8,
    /// With two bytes for each letter, the lower one first. Older versions of PowerShell write logs so.
    Utf16Le,
    /// With two bytes for each letter, the higher one first.
    Utf16Be,
}

impl Encoding {
    /// Tells the encoding by the start of a file, or `None` when it is no text.
    pub fn detect(start: &[u8]) -> Option<Self> {
        if start.starts_with(&[0xFF, 0xFE]) {
            return Some(Self::Utf16Le);
        }
        if start.starts_with(&[0xFE, 0xFF]) {
            return Some(Self::Utf16Be);
        }
        // Logs can have signs for colours and sounds, but other files have more than these
        let is_text = start.iter().all(|byte| {
            !byte.is_ascii_control()
                || matches!(byte, b'\t' | b'\n' | b'\r' | 0x07 | 0x08 | 0x0C | 0x1B)
        });
        (is_text && !start.is_empty()).then_some(Self::Utf8)
    }
}

/// Reads a text and gives it out in UTF-8, without the mark at its start.
pub struct TextReader<R> {
    /// Where the text comes from.
    source: R,
    /// How it is written there.
    encoding: Encoding,
    /// What was read and isn't given out yet, in UTF-8.
    ready: Vec<u8>,
    /// How much of `ready` was given out.
    given: usize,
    /// The first bytes of a letter whose others weren't read yet.
    rest: Vec<u8>,
    /// Whether nothing was read yet.
    is_start: bool,
}

impl<R: Read> TextReader<R> {
    /// Prepares reading a text with this encoding.
    pub fn new(source: R, encoding: Encoding) -> Self {
        Self {
            source,
            encoding,
            ready: Vec::new(),
            given: 0,
            rest: Vec::new(),
            is_start: true,
        }
    }

    /// Reads the next part. There is none left when `ready` stays empty.
    fn read_part(&mut self) -> io::Result<()> {
        self.ready.clear();
        self.given = 0;
        while self.ready.is_empty() {
            let mut part = std::mem::take(&mut self.rest);
            let count = self
                .source
                .by_ref()
                .take(STEP as u64)
                .read_to_end(&mut part)?;
            if count == 0 && part.is_empty() {
                return Ok(());
            }
            self.decode(part, count == 0);
            if std::mem::take(&mut self.is_start) && self.ready.starts_with("\u{FEFF}".as_bytes()) {
                self.ready.drain(.."\u{FEFF}".len());
            }
        }
        Ok(())
    }

    /// Puts `part` into `ready`. Half a letter at its end waits for the next part unless this is the last.
    fn decode(&mut self, mut part: Vec<u8>, is_last: bool) {
        let from_bytes = match self.encoding {
            Encoding::Utf8 => {
                self.ready = part;
                return;
            }
            Encoding::Utf16Le => u16::from_le_bytes,
            Encoding::Utf16Be => u16::from_be_bytes,
        };
        let unit = |pair: &[u8; 2]| from_bytes(*pair);
        if !is_last {
            let whole = part.len() / 2 * 2;
            let last = part[..whole].last_chunk::<2>().map(unit);
            // The first half of a letter that needs two units
            let is_half = last.is_some_and(|unit| (0xD800..0xDC00).contains(&unit));
            self.rest = part.split_off(if is_half { whole - 2 } else { whole });
        }
        let (pairs, _) = part.as_chunks::<2>();
        let text: String = char::decode_utf16(pairs.iter().map(unit))
            .map(|letter| letter.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        self.ready = text.into_bytes();
    }
}

impl<R: Read> Read for TextReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.given == self.ready.len() {
            self.read_part()?;
        }
        let count = (&self.ready[self.given..]).read(buffer)?;
        self.given += count;
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    //! Tests that texts arrive whole in every encoding.

    use super::*;

    /// Returns the text in `content`, read in the encoding that it seems to have.
    fn read(content: &[u8]) -> String {
        let encoding = Encoding::detect(content).unwrap();
        let mut text = String::new();
        TextReader::new(content, encoding)
            .read_to_string(&mut text)
            .unwrap();
        text
    }

    /// A text with letters that need several bytes, at every place where parts are cut.
    mod given_a_long_text {
        use super::*;

        #[test]
        fn when_it_is_read_then_no_letter_is_lost_and_the_mark_is_gone() {
            for shift in 0..4 {
                let text = "x".repeat(shift) + &"ü😀a".repeat(STEP / 4);
                let units: Vec<u16> = format!("\u{FEFF}{text}").encode_utf16().collect();
                let little: Vec<u8> = units.iter().copied().flat_map(u16::to_le_bytes).collect();
                let big: Vec<u8> = units.iter().copied().flat_map(u16::to_be_bytes).collect();

                assert!(read(format!("\u{FEFF}{text}").as_bytes()) == text);
                assert!(read(&little) == text);
                assert!(read(&big) == text);
            }
        }
    }

    /// A text that ends in the middle of a letter.
    mod given_a_text_that_is_cut_off {
        use super::*;

        #[test]
        fn when_it_is_read_then_the_rest_is_there() {
            assert_eq!(read(&[0xFF, 0xFE, b'a', 0, b'b']), "a");
            assert_eq!(read(&[0xFF, 0xFE, b'a', 0, 0x3D, 0xD8]), "a\u{FFFD}");
        }
    }

    /// Files that are no text.
    mod given_other_files {
        use super::*;

        #[test]
        fn when_their_start_is_looked_at_then_there_is_no_encoding() {
            assert_eq!(Encoding::detect(b"MZ\x90\x00\x03"), None);
            assert_eq!(Encoding::detect(b""), None);
            assert_eq!(
                Encoding::detect(b"\x1b[32mINFO\x1b[0m"),
                Some(Encoding::Utf8)
            );
        }
    }
}
