//! Finds phone numbers.

use regex::bytes::{Match, Regex};

use crate::report::PersonalDataKind;
use crate::secrets::GAP;
use crate::secrets::hit::{Hit, Hits};

/// The fewest and most digits of a number that starts with a plus.
const INTERNATIONAL: std::ops::RangeInclusive<usize> = 10..=15;

/// The fewest and most digits of a number with a name in front of it.
const NAMED: std::ops::RangeInclusive<usize> = 7..=15;

/// Finds phone numbers.
pub struct PhoneNumbers {
    /// Finds numbers that start with a plus and the code of a country.
    international: Regex,
    /// Finds numbers with a name in front of them, such as `phone=`.
    named: Regex,
}

impl PhoneNumbers {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when a pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        // Addresses of websites write the plus as %2B
        let international = Regex::new(r"(?-u)(?:\+|%2B)[1-9](?:[ /-]?\(?[0-9]\)?){9,18}")?;
        let named = Regex::new(&format!(
            r"(?i-u)(?:\b(?:tel|fax|handy|mobil|msisdn)|(?:phone|telefon|mobile|rufnummer))(?:[ _-]?(?:number|nummer|no|nr))?{GAP}[:=]{GAP}((?:\+|%2B)?\(?[0-9][0-9 ()/-]{{4,22}}[0-9])"
        ))?;
        Ok(Self {
            international,
            named,
        })
    }

    /// Adds the phone numbers in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        let named = self.named.captures_iter(text);
        for number in named.filter_map(|found| found.get(1)) {
            if NAMED.contains(&count_digits(number)) && ends_with(number, text) {
                hits.add(Hit::of_person(
                    PersonalDataKind::PhoneNumber,
                    number.range(),
                ));
            }
        }
        for number in self.international.find_iter(text) {
            // A plus can also stand between two numbers
            let starts_word = text[..number.start()]
                .last()
                .is_none_or(|before| !before.is_ascii_alphanumeric() && *before != b')');
            if starts_word
                && INTERNATIONAL.contains(&count_digits(number))
                && ends_with(number, text)
            {
                hits.add(Hit::of_person(
                    PersonalDataKind::PhoneNumber,
                    number.range(),
                ));
            }
        }
    }
}

/// Returns how many digits a number has, or zero when it only stands for one, such as `+1234567890`.
fn count_digits(number: Match<'_>) -> usize {
    let bytes = number.as_bytes();
    let bytes = bytes.strip_prefix(b"%2B").unwrap_or(bytes);
    let digits: Vec<u8> = bytes.iter().copied().filter(u8::is_ascii_digit).collect();
    let is_repeated = digits.windows(2).all(|pair| pair[0] == pair[1]);
    let is_counted = digits.windows(2).take(8).all(|pair| pair[0] + 1 == pair[1]);
    if is_repeated || is_counted {
        return 0;
    }
    digits.len()
}

/// Returns whether the number really ends there, and isn't a time, a longer number or part of a word.
fn ends_with(number: Match<'_>, text: &[u8]) -> bool {
    match &text[number.end()..] {
        [b':' | b'.' | b',', next, ..] => !next.is_ascii_digit(),
        [next, ..] => !next.is_ascii_alphanumeric() && *next != b'_',
        [] => true,
    }
}
