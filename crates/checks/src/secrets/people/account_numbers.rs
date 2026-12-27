//! Finds the numbers of bank accounts in the international format, which is called IBAN.

use regex::bytes::Regex;

use crate::report::PersonalDataKind;
use crate::secrets::hit::{Hit, Hits};

/// The code of each country, with how long its numbers are.
const LENGTHS: &str = "\
    AD24 AE23 AL28 AT20 AZ28 BA20 BE16 BG22 BH22 BR29 BY28 CH21 CR22 CY28 CZ24 DE22 \
    DK18 DO28 EE20 EG29 ES24 FI18 FO18 FR27 GB22 GE22 GI23 GL18 GR27 GT28 HR21 HU28 \
    IE22 IL23 IQ23 IS26 IT27 JO30 KW30 KZ20 LB28 LC32 LI21 LT20 LU20 LV21 MC27 MD24 \
    ME22 MK19 MR27 MT31 MU30 NL18 NO15 PK24 PL28 PS29 PT25 QA29 RO24 RS22 SA24 SC31 \
    SE24 SI19 SK24 SM27 ST25 SV28 TL23 TN24 TR26 UA29 VG24 XK20";

/// Finds account numbers.
pub struct AccountNumbers(Regex);

impl AccountNumbers {
    /// Prepares the search.
    ///
    /// # Errors
    ///
    /// Fails when the pattern is wrong.
    pub fn new() -> Result<Self, regex::Error> {
        Regex::new(r"(?-u)\b[A-Z]{2}[0-9]{2} ?[A-Z0-9]").map(Self)
    }

    /// Adds the account numbers in `text` to `hits`.
    pub fn find(&self, text: &[u8], hits: &mut Hits) {
        for start in self.0.find_iter(text).map(|found| found.start()) {
            if let Some(length) = length_of_number(&text[start..]) {
                let range = start..start + length;
                hits.add(Hit::of_person(PersonalDataKind::AccountNumber, range));
            }
        }
    }
}

/// Returns how many bytes the account number at the start of `text` has, with its spaces. Returns `None`
/// when there is none.
fn length_of_number(text: &[u8]) -> Option<usize> {
    let country = text.first_chunk::<2>()?;
    let mut lengths = LENGTHS.split(' ');
    let count = lengths.find_map(|entry| entry.as_bytes().strip_prefix(country))?;
    let count: usize = std::str::from_utf8(count).ok()?.parse().ok()?;
    let mut number = Vec::with_capacity(count);
    let mut end = 0;
    while number.len() < count {
        // People write it in groups of four
        if number.len() % 4 == 0 && end > 0 && text.get(end) == Some(&b' ') {
            end += 1;
        }
        let sign = text.get(end)?;
        if !sign.is_ascii_uppercase() && !sign.is_ascii_digit() {
            return None;
        }
        number.push(*sign);
        end += 1;
    }
    let goes_on = text
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    (!goes_on && is_valid(&number)).then_some(end)
}

/// Returns whether the two check digits fit to the others. A number made by chance passes this once in 97
/// times.
fn is_valid(number: &[u8]) -> bool {
    let (start, rest) = number.split_at(4);
    let remainder = rest
        .iter()
        .chain(start)
        .fold(0_u32, |sum, sign| match sign {
            b'0'..=b'9' => (sum * 10 + u32::from(sign - b'0')) % 97,
            // Letters count from ten on
            _ => (sum * 100 + u32::from(sign - b'A') + 10) % 97,
        });
    remainder == 1
}
