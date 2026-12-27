//! Tests what is found in photos and files inside other files.

use checks::{Finding, Gap, Place, Report, TextPart, check_bytes};
use test_files::exif::Tag;
use test_files::image::{self, Jpeg};
use test_files::pdf::{Document, Page};
use test_files::powerpoint::{Presentation, placeholder};
use test_files::{excel, word};

/// Checks a file.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(content: Vec<u8>) -> Report {
    check_bytes(content).expect("the file is valid")
}

/// Returns a photo that tells where it was taken, with which camera and whose it is.
fn photo() -> Vec<u8> {
    Jpeg::default()
        .field(image::text(Tag::Model, "Phone 9"))
        .field(image::text(Tag::Artist, "Erika Muster"))
        .location(([54, 30, 0], "N"), ([7, 15, 0], "E"))
        .build()
}

/// Returns a workbook with a visible sheet, and with a hidden one if there should be more.
fn workbook(has_hidden_sheet: bool) -> Vec<u8> {
    let cells = "<sheetData><row r='1'><c r='A1' t='str'><v>Margin</v></c></row></sheetData>";
    let workbook = excel::Workbook::default().sheet("Offer", "visible", cells);
    if has_hidden_sheet {
        workbook.sheet("Purchase", "hidden", cells).build()
    } else {
        workbook.build()
    }
}

/// Returns what kind of thing each finding is about, the name of the inner file and its place.
#[expect(clippy::panic, reason = "a test may stop here")]
fn found(report: &Report) -> Vec<(&'static str, Option<&str>, &Place)> {
    report
        .findings
        .iter()
        .map(|finding| {
            let (kind, name, place) = match finding {
                Finding::Location { place, .. } => ("location", None, place),
                Finding::Property { place, .. } => ("property", None, place),
                Finding::HiddenSheet { place, .. } => ("hidden sheet", None, place),
                Finding::AttachedFile { name, place, .. } => ("file", name.as_deref(), place),
                other => panic!("expected no {other:?}"),
            };
            match place {
                Place::Inside { file, holder, .. } => (kind, file.as_deref(), holder.as_ref()),
                place => (kind, name, place),
            }
        })
        .collect()
}

/// Documents of each kind with a photo.
mod given_a_photo_inside {
    use super::*;

    #[test]
    fn when_it_is_in_a_word_document_then_its_paragraph_is_found() {
        let body = "<w:p><w:r><w:t>Our stock</w:t></w:r></w:p>\
            <w:p><w:r><w:t>Seen from above</w:t><w:drawing><a:blip r:embed='r0'/></w:drawing></w:r></w:p>";
        let report = check(
            word::Document::new(body)
                .object("image", "media/image1.jpeg", photo())
                .build(),
        );

        let place = Place::Paragraph {
            part: TextPart::Body,
            number: 2,
            heading: None,
            excerpt: Some("Seen from above".to_owned()),
        };
        assert_eq!(
            found(&report),
            [
                ("location", Some("image1.jpeg"), &place),
                ("property", Some("image1.jpeg"), &place)
            ]
        );
        assert_eq!(report.not_checked, [Gap::TextInImages]);
    }

    #[test]
    fn when_it_is_in_a_workbook_then_its_sheet_is_found() {
        let report = check(
            excel::Workbook::default()
                .sheet("Offer", "visible", "<sheetData/>")
                .sheet("Stock", "visible", "<sheetData/>")
                .object("image", "media/image1.jpeg", photo())
                .build(),
        );

        let place = Place::Sheet {
            name: "Stock".to_owned(),
            cells: None,
        };
        assert_eq!(found(&report)[0], ("location", Some("image1.jpeg"), &place));
    }

    #[test]
    fn when_it_is_in_a_presentation_then_its_first_slide_is_found_once() {
        let title = placeholder("title", "Stock");
        let report = check(
            Presentation::default()
                .slide("")
                .slide(&title)
                .object("image", "media/image1.jpeg", photo())
                .build(),
        );

        let place = Place::Slide {
            number: 2,
            title: Some("Stock".to_owned()),
            object: None,
        };
        assert_eq!(
            found(&report),
            [
                ("location", Some("image1.jpeg"), &place),
                ("property", Some("image1.jpeg"), &place)
            ]
        );
    }

    #[test]
    fn when_no_text_shows_it_then_it_belongs_to_the_whole_document() {
        let report = check(
            word::Document::new("<w:p/>")
                .object("image", "media/image1.jpeg", photo())
                .build(),
        );

        assert_eq!(
            found(&report)[0],
            ("location", Some("image1.jpeg"), &Place::Document)
        );
    }

    #[test]
    fn when_it_is_in_a_pdf_then_its_page_is_found_also_in_a_group_that_holds_itself() {
        for is_in_group in [false, true] {
            let page = Page::new().photo(photo(), is_in_group);
            let report = check(Document::new(vec![Page::new(), page]).build());

            let found = found(&report);
            assert_eq!(found.len(), 2);
            assert!(
                matches!(found[0], ("location", None, Place::Page { page: 2, .. })),
                "got {found:?}"
            );
        }
    }

    #[test]
    fn when_it_tells_what_is_known_already_then_only_the_rest_is_found() {
        let report = check(
            word::Document::new("<w:p/>")
                .core("<dc:creator>Erika Muster</dc:creator>")
                .object("image", "media/image1.jpeg", photo())
                .build(),
        );

        assert_eq!(
            found(&report),
            [
                ("location", Some("image1.jpeg"), &Place::Document),
                ("property", None, &Place::Document)
            ]
        );
    }

    #[test]
    fn when_it_only_tells_what_rarely_matters_then_nothing_is_found() {
        let content = Jpeg::default()
            .field(image::text(Tag::Model, "Phone 9"))
            .build();
        let report = check(
            word::Document::new("<w:p/>")
                .object("image", "media/image1.jpeg", content)
                .build(),
        );

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::TextInImages]);
    }
}

/// Documents of each kind with a workbook.
mod given_a_workbook_inside {
    use super::*;

    #[test]
    fn when_it_has_a_hidden_sheet_then_the_file_and_the_sheet_are_found() {
        let body = "<w:p><w:r><w:object><o:OLEObject r:id='r0'/></w:object></w:r></w:p>";
        let report = check(
            word::Document::new(body)
                .object("package", "embeddings/Table.xlsx", workbook(true))
                .build(),
        );

        let place = Place::Paragraph {
            part: TextPart::Body,
            number: 1,
            heading: None,
            excerpt: None,
        };
        assert_eq!(
            found(&report),
            [
                ("hidden sheet", Some("Table.xlsx"), &place),
                ("file", Some("Table.xlsx"), &place)
            ]
        );
        assert_eq!(report.not_checked, []);
    }

    #[test]
    fn when_it_is_the_table_of_a_chart_then_it_matters_little() {
        let chart = Presentation::default().slide("").object(
            "package",
            "embeddings/Sheet1.xlsx",
            workbook(false),
        );

        let report = check(chart.build());

        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].severity(), checks::Severity::Low);
    }

    #[test]
    fn when_it_is_attached_to_a_pdf_then_its_hidden_sheet_is_found() {
        let content = Document::new(vec![Page::new()])
            .attach_file("prices.xlsx", workbook(true))
            .build();

        let report = check(content);

        assert_eq!(
            found(&report),
            [
                ("hidden sheet", Some("prices.xlsx"), &Place::Document),
                ("file", Some("prices.xlsx"), &Place::Document)
            ]
        );
        let Finding::HiddenSheet {
            place: Place::Inside { place, .. },
            ..
        } = &report.findings[0]
        else {
            panic!("expected a place inside, got {:?}", report.findings[0]);
        };
        assert_eq!(
            **place,
            Place::Sheet {
                name: "Purchase".to_owned(),
                cells: None
            }
        );
    }
}

/// Documents with files that can't be checked.
mod given_an_unreadable_file_inside {
    use super::*;

    #[test]
    fn when_it_is_damaged_or_of_another_kind_then_the_rest_is_checked_and_the_report_says_so() {
        let mut damaged = photo();
        damaged.truncate(20);
        for content in [damaged, b"GIF89a".to_vec(), Vec::new()] {
            let report = check(
                word::Document::new(
                    "<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>900</w:t></w:r></w:p>",
                )
                .object("image", "media/image1.jpeg", content)
                .build(),
            );

            assert_eq!(report.findings.len(), 1);
            assert_eq!(report.not_checked, [Gap::TextInImages, Gap::EmbeddedFiles]);
        }
    }

    #[test]
    fn when_files_are_inside_each_other_for_ever_then_the_check_ends() {
        let mut content = workbook(true);
        for _ in 0..5 {
            content = Document::new(vec![Page::new()])
                .attach_file("next.pdf", content)
                .build();
        }

        let report = check(content);

        assert_eq!(report.findings.len(), 4);
        assert_eq!(report.not_checked, [Gap::EmbeddedFiles]);
    }
}
