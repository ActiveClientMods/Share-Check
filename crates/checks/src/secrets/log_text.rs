//! Looks for secrets in logs and other texts, part by part, so they can be of any size.

use std::io::{self, Read};

use super::found_in_text::FoundInText;
use super::scanner::Scanner;
use crate::Options;
use crate::error::CheckError;
use crate::report::Place;

/// How much is searched at once, in bytes.
const BLOCK: usize = 1024 * 1024;

/// How much of the end of a block is searched again with the next one, in bytes. A secret with its name is
/// shorter, so it is always whole in one of them.
const OVERLAP: usize = 32 * 1024;

/// A place in a text.
#[derive(Clone, Copy)]
struct Position {
    /// The line, starting at 1.
    line: u32,
    /// The letter in this line, starting at 1.
    column: u32,
}

impl Position {
    /// Moves behind `text`.
    fn advance(&mut self, text: &[u8]) {
        let lines = text.iter().filter(|byte| **byte == b'\n').count();
        let last_line = match text.iter().rposition(|byte| *byte == b'\n') {
            Some(end) => {
                self.column = 1;
                &text[end + 1..]
            }
            None => text,
        };
        // The further bytes of a letter start with these two bits
        let letters = last_line
            .iter()
            .filter(|byte| **byte & 0xC0 != 0x80)
            .count();
        self.line = self
            .line
            .saturating_add(u32::try_from(lines).unwrap_or(u32::MAX));
        self.column = self
            .column
            .saturating_add(u32::try_from(letters).unwrap_or(u32::MAX));
    }

    /// Returns this as the place of a finding.
    fn place(self) -> Place {
        Place::Line {
            line: self.line,
            column: self.column,
        }
    }
}

/// Returns the secrets in a text, and the data about people if it is searched for.
///
/// # Errors
///
/// Fails when the text can't be read.
pub fn read_log(text: impl Read, options: Options) -> Result<FoundInText, CheckError> {
    read_in_blocks(text, options, BLOCK, OVERLAP)
}

/// Does what [`read_log`] says with blocks of this size.
fn read_in_blocks(
    mut text: impl Read,
    options: Options,
    size: usize,
    overlap: usize,
) -> Result<FoundInText, CheckError> {
    let scanner = Scanner::new(options)?;
    let mut found = FoundInText::default();
    let mut position = Position { line: 1, column: 1 };
    let mut block = Vec::new();
    loop {
        let is_last = fill(&mut text, &mut block, size)?;
        blank_colors(&mut block);
        let end = if is_last {
            block.len()
        } else {
            end_of_block(&block, block.len() - overlap)
        };
        let mut done = 0;
        for hit in scanner.find_all(&block) {
            // The next block starts at the end and has these too
            if hit.start >= end {
                continue;
            }
            let start = hit.value.start;
            let mut place = position;
            place.advance(&block[done..start]);
            // A value can start behind the end when only its name is in front of it
            if start <= end {
                position = place;
                done = start;
            }
            found.add(&block, hit, place.place());
        }
        if is_last {
            return Ok(found);
        }
        position.advance(&block[done..end]);
        block.drain(..end);
    }
}

/// Reads until `block` has this size. Returns whether the text ended.
fn fill(text: &mut impl Read, block: &mut Vec<u8>, size: usize) -> io::Result<bool> {
    let missing = size - block.len();
    let count = text.by_ref().take(missing as u64).read_to_end(block)?;
    Ok(count < missing)
}

/// Puts spaces in place of the signs that color the output of a program, such as `ESC[32m`. They would
/// stick to names and secrets. All other places stay the same.
fn blank_colors(text: &mut [u8]) {
    let mut rest = text;
    while let Some(start) = rest.windows(2).position(|pair| pair == b"\x1b[") {
        rest = &mut rest[start..];
        let codes = rest[2..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit() || **byte == b';')
            .count();
        // The letter at the end says what the codes are for
        let end = rest.len().min(codes + 3);
        rest[..end].fill(b' ');
        rest = &mut rest[end..];
    }
}

/// Returns where a block ends that may end at `latest`: behind a line if possible.
fn end_of_block(block: &[u8], latest: usize) -> usize {
    let middle = latest / 2;
    block[middle..latest]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(latest, |line| middle + line + 1)
}
