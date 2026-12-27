//! Texts outside of pages, such as comments and names.

/// The most letters of a text that a report holds. Nobody reads more of it in the window.
const LONGEST_TEXT: usize = 1000;

/// What the bytes 0x18 to 0x1F stand for in the encoding of PDF files.
const ACCENTS: [char; 8] = ['˘', 'ˇ', 'ˆ', '˙', '˝', '˛', '˚', '˜'];

/// What the bytes 0x80 to 0xA0 stand for in the encoding of PDF files. All others are as in Latin-1.
const SIGNS: [char; 33] = [
    '•', '†', '‡', '…', '—', '–', 'ƒ', '⁄', '‹', '›', '−', '‰', '„', '“', '”', '‘', '’', '‚', '™',
    'ﬁ', 'ﬂ', 'Ł', 'Œ', 'Š', 'Ÿ', 'Ž', 'ı', 'ł', 'œ', 'š', 'ž', '\u{FFFD}', '€',
];

/// Returns a text as people read it, or `None` when there is nothing to read. A very long one is cut and
/// ends with three dots.
pub fn read_text(bytes: &[u8]) -> Option<String> {
    tidy(&decode(bytes))
}

/// Does the same as [`read_text`] with a text that is already decoded.
pub fn tidy(text: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text: String = text
        .chars()
        .filter(|letter| *letter == '\n' || !letter.is_control())
        .collect();
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(match text.char_indices().nth(LONGEST_TEXT) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    })
}

/// Decodes a text. Its first bytes tell the encoding.
fn decode(bytes: &[u8]) -> String {
    if let Some(units) = bytes.strip_prefix(b"\xFE\xFF") {
        let units: Vec<u16> = units
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(u16::from_be_bytes)
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(text) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        return String::from_utf8_lossy(text).into_owned();
    }
    bytes.iter().copied().map(letter).collect()
}

/// Returns the letter for a byte in the encoding of PDF files.
fn letter(byte: u8) -> char {
    match byte {
        0x18..=0x1F => ACCENTS[usize::from(byte - 0x18)],
        0x80..=0xA0 => SIGNS[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

#[cfg(test)]
mod tests {
    //! Tests that texts are read as they were written.

    use super::*;

    /// The same text in each encoding.
    mod given_a_text_in_any_encoding {
        use super::*;

        #[test]
        fn when_it_is_read_then_it_is_right() {
            let encoded: [&[u8]; 3] = [
                b"\xFE\xFF\x00P\x00r\x00e\x00i\x00s\x00 \x20\xAC",
                b"\xEF\xBB\xBFPreis \xE2\x82\xAC",
                b"Preis \xA0",
            ];

            for bytes in encoded {
                assert_eq!(read_text(bytes).as_deref(), Some("Preis €"));
            }
        }
    }

    /// A text with line ends of all systems and signs that nobody sees.
    mod given_a_text_with_invisible_signs {
        use super::*;

        #[test]
        fn when_it_is_read_then_only_plain_line_ends_stay() {
            assert_eq!(
                read_text(b" a\r\nb\rc\nd\x00\x07 ").as_deref(),
                Some("a\nb\nc\nd")
            );
        }

        #[test]
        fn when_there_is_nothing_else_then_there_is_no_text() {
            assert_eq!(read_text(b" \r\n\x00"), None);
            assert_eq!(read_text(b"\xFE\xFF"), None);
        }
    }

    /// Text that is cut off in the middle of a letter.
    mod given_a_damaged_text {
        use super::*;

        #[test]
        fn when_it_is_read_then_the_rest_is_there() {
            assert_eq!(read_text(b"\xFE\xFF\x00a\x00").as_deref(), Some("a"));
        }
    }

    /// Texts around the limit.
    mod given_a_long_text {
        use super::*;

        #[test]
        fn when_it_is_read_then_it_is_cut_only_beyond_the_limit() {
            let fits = "ü".repeat(LONGEST_TEXT);
            let encoded = |text: &str| [b"\xEF\xBB\xBF", text.as_bytes()].concat();

            assert_eq!(read_text(&encoded(&fits)), Some(fits.clone()));
            assert_eq!(
                read_text(&encoded(&format!("{fits}ü"))),
                Some(format!("{fits}…"))
            );
        }
    }
}
