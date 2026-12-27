//! Joins letters into lines of text.

use hayro_interpret::kurbo::Rect;

use super::letter::{Letter, UNKNOWN};
use crate::report::Cover;

/// How far a letter may be from where the last one ended to be in the same line, as a part of its size.
const LONGEST_GAP: f64 = 1.5;

/// A gap above this counts as a space, as a part of the size of the letters.
const SPACE: f64 = 0.2;

/// How far the baseline may move within a line, as a part of the size of the letters.
const BASELINE_SHIFT: f64 = 0.35;

/// Two letters closer than this are in the same place, as a part of their size.
const SAME_PLACE: f64 = 0.3;

/// Text on one line whose letters are of the same kind.
pub struct Line<K> {
    /// The text.
    pub text: String,
    /// The kind of its letters, such as what covers them.
    pub kind: K,
    /// The box around it on the page.
    pub area: Rect,
}

/// Returns the covered text among the letters of a page, line by line.
///
/// Text that is painted a second time and visible there is left out, as are lines
/// without a letter or digit, such as the dots of a form field.
pub fn covered_lines(letters: &[Letter]) -> Vec<Line<Cover>> {
    joined_lines(letters, |letter| {
        letter
            .cover()
            .filter(|_| !is_visible_elsewhere(letter, letters))
    })
}

/// Returns the text of the letters that have a kind, line by line. A line has letters of one kind only.
///
/// Lines without a letter or digit are left out.
pub fn joined_lines<K: Copy + PartialEq>(
    letters: &[Letter],
    kind_of: impl Fn(&Letter) -> Option<K>,
) -> Vec<Line<K>> {
    let mut lines: Vec<Line<K>> = Vec::new();
    for group in groups(letters, kind_of) {
        let Some(line) = line_of(&group) else {
            continue;
        };
        let is_repeated = lines
            .iter()
            .any(|known| known.text == line.text && known.area.overlaps(line.area));
        if !is_repeated {
            lines.push(line);
        }
    }
    lines
}

/// A letter with its kind, and whether a space goes before it.
struct Part<'a, K> {
    /// The letter.
    letter: &'a Letter,
    /// Its kind.
    kind: K,
    /// Whether a space goes before it.
    after_space: bool,
}

/// Splits the letters that have a kind into groups that are next to each other with the same one.
fn groups<K: Copy + PartialEq>(
    letters: &[Letter],
    kind_of: impl Fn(&Letter) -> Option<K>,
) -> Vec<Vec<Part<'_, K>>> {
    let mut groups: Vec<Vec<Part<'_, K>>> = Vec::new();
    let mut after_space = false;
    for letter in letters {
        if letter.is_space() {
            after_space = true;
            continue;
        }
        if let Some(kind) = kind_of(letter) {
            let last = groups.last_mut().filter(|group| {
                group
                    .last()
                    .is_some_and(|last| last.kind == kind && follows(last.letter, letter))
            });
            match last {
                Some(group) => {
                    let gap = group
                        .last()
                        .map_or(0.0, |last| last.letter.end.distance(letter.start));
                    group.push(Part {
                        letter,
                        kind,
                        after_space: after_space || gap > SPACE * letter.size,
                    });
                }
                None => groups.push(vec![Part {
                    letter,
                    kind,
                    after_space: false,
                }]),
            }
        }
        after_space = false;
    }
    groups
}

/// Returns whether `next` continues the line after `last`.
fn follows(last: &Letter, next: &Letter) -> bool {
    let size = last.size.max(next.size);
    let direction = last.end - last.start;
    let step = next.start - last.end;
    let length = direction.hypot();
    if length == 0.0 {
        return step.hypot() <= SAME_PLACE * size;
    }
    let along = step.dot(direction) / length;
    let across = step.cross(direction).abs() / length;
    across <= BASELINE_SHIFT * size && (-SAME_PLACE * size..=LONGEST_GAP * size).contains(&along)
}

/// Returns whether one of the letters shows the same in the same place without a cover.
///
/// It can be on top of the cover, or below as the shadow of a letter.
fn is_visible_elsewhere(letter: &Letter, letters: &[Letter]) -> bool {
    letters.iter().any(|other| {
        other.is_drawn
            && other.cover().is_none()
            && other.start.distance(letter.start) <= SAME_PLACE * letter.size
            && other.text == letter.text
    })
}

/// Returns the line of a group, unless it says nothing.
fn line_of<K: Copy>(group: &[Part<'_, K>]) -> Option<Line<K>> {
    let first = group.first()?;
    let mut text = String::new();
    let mut area = first.letter.area;
    for part in group {
        if part.after_space {
            text.push(' ');
        }
        text.push_str(&part.letter.text);
        area = area.union(part.letter.area);
    }
    let says_something = text
        .chars()
        .any(|letter| letter.is_alphanumeric() || letter == UNKNOWN);
    says_something.then_some(Line {
        text,
        kind: first.kind,
        area,
    })
}
