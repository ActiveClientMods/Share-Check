//! Reads what is hidden on a sheet.

use crate::error::CheckError;
use crate::office::Package;
use crate::report::Direction;
use crate::text::Sample;
use crate::xml::{Element, Visitor, XmlError};

/// How many columns a sheet of Excel has.
const COLUMNS: u32 = 16_384;

/// What matters of the cells of a sheet.
pub struct Cells {
    /// What is in the first cells, or `None` when all are empty.
    pub sample: Option<String>,
    /// The hidden rows and columns with something in them.
    pub hidden: Vec<HiddenRange>,
}

/// Neighbouring rows or columns that are hidden.
pub struct HiddenRange {
    /// Whether they are rows or columns.
    pub direction: Direction,
    /// Which ones, as Excel writes them, such as `5:9` or `C:D`.
    pub cells: String,
    /// What is in the first cells.
    pub sample: String,
}

/// Reads the cells of the sheet in the part with this name.
///
/// # Errors
///
/// Fails when the part is damaged or unpacks to too much.
pub fn read_cells(
    package: &mut Package,
    name: &str,
    shared_strings: &[String],
) -> Result<Cells, CheckError> {
    let mut reader = Reader {
        shared_strings,
        sample: Sample::default(),
        rows: Vec::new(),
        columns: Vec::new(),
        column_ranges: vec![None; COLUMNS as usize + 1],
        row: 0,
        column: 0,
        is_row_hidden: false,
        kind: String::new(),
        value: String::new(),
        is_value: false,
        path: Vec::new(),
    };
    package.visit(name, &mut reader)?;

    let rows = named(reader.rows, Direction::Rows, |number| number.to_string());
    let columns = named(reader.columns, Direction::Columns, column_name);
    Ok(Cells {
        sample: reader.sample.text(),
        hidden: rows.into_iter().chain(columns).collect(),
    })
}

/// Rows or columns next to each other, by their numbers.
struct Range {
    /// The first one.
    first: u32,
    /// The last one.
    last: u32,
    /// What is in their first cells.
    sample: Sample,
}

/// Returns the ranges with something in them, with names made by `name`.
fn named(
    ranges: Vec<Range>,
    direction: Direction,
    name: impl Fn(u32) -> String,
) -> Vec<HiddenRange> {
    ranges
        .into_iter()
        .filter_map(|range| {
            Some(HiddenRange {
                direction,
                cells: format!("{}:{}", name(range.first), name(range.last)),
                sample: range.sample.text()?,
            })
        })
        .collect()
}

/// Adds the rows or columns from `first` to `last` to `ranges`. They come in order.
fn add_range(ranges: &mut Vec<Range>, first: u32, last: u32) {
    match ranges.last_mut() {
        Some(range) if range.last.checked_add(1) == Some(first) => range.last = last,
        _ => ranges.push(Range {
            first,
            last,
            sample: Sample::default(),
        }),
    }
}

/// What an element is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// A cell.
    Cell,
    /// The value of a cell.
    Value,
    /// Something else.
    Other,
}

/// Reads the cells of a sheet.
struct Reader<'a> {
    /// The texts that cells refer to by their number.
    shared_strings: &'a [String],
    /// What is in the first cells of the sheet.
    sample: Sample,
    /// The hidden rows.
    rows: Vec<Range>,
    /// The hidden columns.
    columns: Vec<Range>,
    /// For each column the index of its range in `columns`, if it is hidden.
    column_ranges: Vec<Option<usize>>,
    /// The number of the current row.
    row: u32,
    /// The number of the current column.
    column: u32,
    /// Whether the current row is hidden.
    is_row_hidden: bool,
    /// The kind of value in the current cell.
    kind: String,
    /// The value of the current cell.
    value: String,
    /// Whether what comes next is part of the value.
    is_value: bool,
    /// What the open elements are for.
    path: Vec<Role>,
}

impl Reader<'_> {
    /// Reads neighbouring columns with the same look.
    ///
    /// # Errors
    ///
    /// Fails when the attributes are damaged.
    fn read_columns(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let (Some(first), Some(last)) = (number(element, "min")?, number(element, "max")?) else {
            return Ok(());
        };
        let last = last.min(COLUMNS);
        if first > last || !is_hidden(element, "width")? {
            return Ok(());
        }
        add_range(&mut self.columns, first, last);
        let index = self.columns.len() - 1;
        self.column_ranges[first as usize..=last as usize].fill(Some(index));
        Ok(())
    }

    /// Adds the value of the cell that ends to everything it belongs to.
    fn finish_cell(&mut self) {
        let value = std::mem::take(&mut self.value);
        let value = match self.kind.as_str() {
            "s" => value
                .trim()
                .parse()
                .ok()
                .and_then(|index: usize| self.shared_strings.get(index)),
            _ => Some(&value),
        };
        let Some(value) = value else {
            return;
        };
        self.sample.add(self.row, value);
        if self.is_row_hidden
            && let Some(range) = self.rows.last_mut()
        {
            range.sample.add(self.row, value);
        }
        let range = self.column_ranges.get(self.column as usize).copied();
        if let Some(index) = range.flatten() {
            self.columns[index].sample.add(self.row, value);
        }
    }
}

impl Visitor for Reader<'_> {
    fn open(&mut self, element: &Element<'_>) -> Result<(), XmlError> {
        let mut role = Role::Other;
        match element.name().1 {
            "col" => self.read_columns(element)?,
            "row" => {
                self.row = number(element, "r")?.unwrap_or(self.row.saturating_add(1));
                self.column = 0;
                self.is_row_hidden = is_hidden(element, "ht")?;
                if self.is_row_hidden {
                    add_range(&mut self.rows, self.row, self.row);
                }
            }
            "c" => {
                role = Role::Cell;
                let column = element
                    .attribute("r")?
                    .and_then(|name| column_number(&name));
                self.column = column.unwrap_or(self.column.saturating_add(1));
                self.kind = element.attribute("t")?.unwrap_or_default();
                self.value.clear();
            }
            "v" | "t" => role = Role::Value,
            _ => {}
        }
        self.is_value = role == Role::Value;
        self.path.push(role);
        Ok(())
    }

    fn text(&mut self, text: &str) {
        if self.is_value {
            self.value.push_str(text);
        }
    }

    fn close(&mut self) {
        self.is_value = false;
        if self.path.pop() == Some(Role::Cell) {
            self.finish_cell();
        }
    }
}

/// Returns whether a row or column is hidden. Without any size it can't be seen either.
///
/// # Errors
///
/// Fails when the attributes are damaged.
fn is_hidden(element: &Element<'_>, size: &str) -> Result<bool, XmlError> {
    let is_marked = matches!(element.attribute("hidden")?.as_deref(), Some("1" | "true"));
    let size: Option<f64> = element.attribute(size)?.and_then(|text| text.parse().ok());
    Ok(is_marked || size.is_some_and(|size| size <= 0.0))
}

/// Returns an attribute as a number, if it is one.
///
/// # Errors
///
/// Fails when the attributes are damaged.
fn number(element: &Element<'_>, name: &str) -> Result<Option<u32>, XmlError> {
    Ok(element.attribute(name)?.and_then(|text| text.parse().ok()))
}

/// Returns the number of the column in the name of a cell. `B4` is in column 2.
fn column_number(cell: &str) -> Option<u32> {
    let mut number: u32 = 0;
    for letter in cell.bytes().take_while(u8::is_ascii_alphabetic) {
        let digit = u32::from(letter.to_ascii_uppercase() - b'A') + 1;
        number = number.checked_mul(26)?.checked_add(digit)?;
    }
    (number > 0).then_some(number)
}

/// Returns the letters of a column. Column 28 is `AB`.
fn column_name(mut number: u32) -> String {
    let mut letters = Vec::new();
    while number > 0 {
        number -= 1;
        letters.push(char::from(
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"[number as usize % 26],
        ));
        number /= 26;
    }
    letters.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    //! Tests the names of columns.

    use super::*;

    /// Columns with one to three letters.
    mod given_a_column {
        use super::*;

        #[test]
        fn when_its_number_becomes_a_name_and_back_then_it_is_the_same() {
            for (number, name) in [
                (1, "A"),
                (26, "Z"),
                (27, "AA"),
                (703, "AAA"),
                (16_384, "XFD"),
            ] {
                assert_eq!(column_name(number), name);
                assert_eq!(column_number(&format!("{name}12")), Some(number));
            }
        }

        #[test]
        fn when_the_name_makes_no_sense_then_there_is_no_number() {
            assert_eq!(column_number("12"), None);
            assert_eq!(column_number("ZZZZZZZZZZ1"), None);
        }
    }
}
