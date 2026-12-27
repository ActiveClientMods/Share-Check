//! Tests what is found in Excel workbooks.

use checks::{
    CheckError, CheckId, Direction, FileKind, Finding, Gap, Place, PropertyName, Report, Severity,
    check_bytes,
};
use proptest::prelude::*;
use test_files::excel::Workbook;

/// Two rows with a text and a number each.
const CELLS: &str = "<sheetData><row r='1'><c r='A1' t='str'><v>Margin</v></c><c r='B1'><v>42</v></c></row>\
    <row r='2'><c r='A2' t='inlineStr'><is><t>Discount</t></is></c><c r='B2'><v>7</v></c></row></sheetData>";

/// Checks a workbook.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(workbook: Workbook) -> Report {
    check_bytes(workbook.build()).expect("the workbook is valid")
}

/// Returns a workbook with one visible sheet with this content.
fn sheet(content: &str) -> Workbook {
    Workbook::default().sheet("Offer", "visible", content)
}

/// Returns a place on the sheet of [`sheet`].
fn on_sheet(cells: &str) -> Place {
    Place::Sheet {
        name: "Offer".to_owned(),
        cells: Some(cells.to_owned()),
    }
}

/// Returns the finding for hidden rows or columns.
fn hidden(direction: Direction, cells: &str, text: &str) -> Finding {
    Finding::HiddenCells {
        text: text.to_owned(),
        direction,
        severity: Severity::High,
        place: on_sheet(cells),
    }
}

/// Workbooks with sheets that people don't see.
mod given_hidden_sheets {
    use super::*;

    #[test]
    fn when_one_is_hidden_and_one_very_hidden_then_both_are_found_with_their_content() {
        let report = check(sheet(CELLS).sheet("Margin", "hidden", CELLS).sheet(
            "Secret",
            "veryHidden",
            CELLS,
        ));

        let expected = [("Margin", false), ("Secret", true)].map(|(name, is_very_hidden)| {
            Finding::HiddenSheet {
                text: Some("Margin | 42\nDiscount | 7".to_owned()),
                is_very_hidden,
                severity: Severity::High,
                place: Place::Sheet {
                    name: name.to_owned(),
                    cells: None,
                },
            }
        });
        assert_eq!(report.findings, expected);
    }

    #[test]
    fn when_one_is_empty_then_it_matters_little() {
        let report = check(sheet(CELLS).sheet("Table2", "hidden", "<sheetData/>"));

        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].severity(), Severity::Low);
    }

    #[test]
    fn when_it_has_hidden_rows_too_then_only_the_sheet_is_found() {
        let rows =
            "<sheetData><row r='1' hidden='1'><c r='A1' t='str'><v>A</v></c></row></sheetData>";

        let report = check(sheet(CELLS).sheet("Margin", "hidden", rows));

        assert_eq!(report.findings.len(), 1);
    }
}

/// Sheets with rows and columns that people don't see.
mod given_hidden_cells {
    use super::*;

    #[test]
    fn when_rows_are_hidden_then_neighbours_are_one_finding() {
        let report = check(
            sheet(
                "<sheetData><row r='1'><c r='A1' t='s'><v>0</v></c></row>\
                 <row r='2' hidden='1'><c r='A2' t='s'><v>1</v></c></row>\
                 <row r='3' hidden='1'><c r='A3' t='s'><v>1</v></c><c r='B3'><v>5</v></c></row>\
                 <row r='5' ht='0' customHeight='1'><c r='A5' t='s'><v>0</v></c></row></sheetData>",
            )
            .shared_strings("<si><t>Shown</t></si><si><r><t>Dis</t></r><r><t>count</t></r><rPh><t>x</t></rPh></si>"),
        );

        assert_eq!(
            report.findings,
            [
                hidden(Direction::Rows, "2:3", "Discount\nDiscount | 5"),
                hidden(Direction::Rows, "5:5", "Shown"),
            ]
        );
    }

    #[test]
    fn when_columns_are_hidden_then_they_are_found_with_their_letters() {
        let report = check(sheet(&format!(
            "<cols><col min='1' max='1' width='9'/><col min='2' max='2' hidden='1'/><col min='3' max='28' width='0'/></cols>{CELLS}"
        )));

        assert_eq!(
            report.findings,
            [hidden(Direction::Columns, "B:AB", "42\n7")]
        );
    }

    #[test]
    fn when_they_are_empty_then_nothing_is_found() {
        let report = check(sheet(&format!(
            "<cols><col min='5' max='16384' hidden='1'/></cols>{}",
            CELLS.replace(
                "</sheetData>",
                "<row r='3' hidden='1'><c r='A3'/></row></sheetData>"
            )
        )));

        assert_eq!(report.findings, []);
    }
}

/// Sheets with comments.
mod given_comments {
    use super::*;

    /// A note on cell B4 and the notice that Excel adds for a newer comment on cell B5.
    const NOTES: &str = "<authors><author>Erika Muster</author><author>tc={1}</author></authors><commentList>\
        <comment ref='B4' authorId='0'><text><r><t>Too </t></r><r><t>cheap?</t></r></text></comment>\
        <comment ref='B5' authorId='1'><text><t>[Threaded comment] Get a newer Excel</t></text></comment></commentList>";

    /// A newer comment on cell B5 with an answer.
    const THREADS: &str = "<threadedComment ref='B5' personId='{P}'><text>Who pays this?</text></threadedComment>\
        <threadedComment ref='B5' personId='{?}'><text>We do</text></threadedComment>";

    #[test]
    fn when_there_are_old_and_new_ones_then_each_is_found_once_with_its_author() {
        let people = "<person displayName='Max Muster' id='{P}'/>";
        let expected = [
            ("Too cheap?", Some("Erika Muster"), "B4"),
            ("Who pays this?", Some("Max Muster"), "B5"),
            ("We do", None, "B5"),
        ]
        .map(|(text, author, cell)| Finding::Comment {
            text: text.to_owned(),
            author: author.map(str::to_owned),
            severity: Severity::Medium,
            place: on_sheet(cell),
        });

        // The file can name them in any order
        for workbook in [
            sheet(CELLS).comments(NOTES).threads(THREADS),
            sheet(CELLS).threads(THREADS).comments(NOTES),
        ] {
            assert_eq!(check(workbook.people(people)).findings, expected);
        }
    }
}

/// Workbooks that lead to other places.
mod given_links {
    use super::*;

    #[test]
    fn when_they_lead_to_files_then_each_is_found_once_and_websites_are_not() {
        let report = check(
            sheet(CELLS)
                .hyperlink("https://example.com/")
                .hyperlink("mailto:erika@example.com")
                .hyperlink("file:///C:/Users/erika/Plan.docx")
                .link("file:///C:/Users/erika/Plan.docx")
                .link("file:///Z:/Purchase.xlsx"),
        );

        let targets: Vec<&str> = report
            .findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::ExternalLink { target, .. } => Some(target.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            targets,
            [
                "file:///C:/Users/erika/Plan.docx",
                "file:///Z:/Purchase.xlsx"
            ]
        );
    }
}

/// Workbooks with properties.
mod given_properties {
    use super::*;

    #[test]
    fn when_they_are_checked_then_author_and_folder_are_found() {
        let report = check(
            sheet(CELLS)
                .core("<dc:creator>Erika Muster</dc:creator>")
                .folder("C:\\Users\\erika\\Offers\\"),
        );

        let expected = [
            (PropertyName::Author, "Erika Muster"),
            (PropertyName::Folder, "C:\\Users\\erika\\Offers\\"),
        ]
        .map(|(name, value)| Finding::Property {
            name,
            value: value.to_owned(),
            severity: Severity::Medium,
            place: Place::Document,
        });
        assert_eq!(report.findings, expected);
    }
}

/// A workbook in which people see everything.
mod given_a_plain_workbook {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_all_checks_are_named() {
        let report = check(sheet(CELLS));

        assert_eq!(report.file_kind, FileKind::Excel);
        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, []);
        assert_eq!(
            report.checked,
            [
                CheckId::HiddenSheets,
                CheckId::HiddenCells,
                CheckId::Comments,
                CheckId::ExternalLinks,
                CheckId::Properties,
                CheckId::EmbeddedFiles
            ]
        );
    }

    #[test]
    fn when_it_holds_more_than_cells_then_the_report_says_that_nobody_looked_at_it() {
        let report = check(
            sheet(CELLS)
                .file("xl/media/image1.png")
                .file("xl/pivotCache/pivotCacheRecords1.xml")
                .file("xl/connections.xml"),
        );

        assert_eq!(
            report.not_checked,
            [
                Gap::TextInImages,
                Gap::PivotData,
                Gap::DataConnections,
                Gap::EmbeddedFiles
            ]
        );
    }
}

/// Files that can't be read.
mod given_a_damaged_workbook {
    use super::*;

    #[test]
    fn when_a_sheet_is_cut_off_then_it_is_damaged() {
        let result = check_bytes(sheet("<sheetData><row>").build());

        assert!(matches!(result, Err(CheckError::Damaged(_))));
    }

    #[test]
    fn when_numbers_make_no_sense_then_the_check_ends() {
        let report = check(sheet(
            "<cols><col min='9' max='2' hidden='1'/><col min='1' max='4294967295' hidden='1'/></cols><sheetData>\
             <row r='4294967295' hidden='1'><c r='ZZZZZZZZZ1'><v>1</v></c></row><row hidden='1'><c t='s'><v>99</v></c></row></sheetData>",
        ));

        assert_eq!(
            report.findings,
            [
                hidden(Direction::Rows, "4294967295:4294967295", "1"),
                hidden(Direction::Columns, "A:XFD", "1"),
            ]
        );
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20)
        ) {
            let mut content = sheet(CELLS).sheet("Margin", "hidden", CELLS).build();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }
    }
}
