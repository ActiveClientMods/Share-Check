//! Tests which comments and attached files are found.

use checks::{CheckId, Finding, PageArea, Place, Report, check_bytes};
use test_files::pdf::{Annotation, Box, Document, Page, build};

/// Where the annotations of the tests lie, in points from the lower left corner.
const AREA: Box = [72.0, 700.0, 72.0, 36.0];

/// Checks a document.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(content: Vec<u8>) -> Report {
    check_bytes(content).expect("the document is valid")
}

/// Returns a page with a comment of this kind by Erika Muster.
fn page_with(kind: &'static str, text: &'static str) -> Page {
    Page::new().annotation(Annotation::Comment {
        area: AREA,
        kind,
        text,
        author: "Erika Muster",
    })
}

/// Returns whether `place` is where the annotations of the tests lie, on this page.
fn is_at_annotation(place: &Place, number: u32) -> bool {
    let expected = PageArea {
        left: 25.4,
        top: 37.4,
        width: 25.4,
        height: 12.7,
    };
    matches!(place, Place::Page { page, area, .. } if *page == number && *area == expected)
}

/// Pages with something that has a text.
mod given_a_comment {
    use super::*;

    #[test]
    fn when_it_is_on_the_second_page_then_text_author_and_place_are_found() {
        let report = check(build(vec![
            Page::new(),
            page_with("Text", "Zu teuer für März"),
        ]));

        let [
            Finding::Comment {
                text,
                author,
                place,
                ..
            },
        ] = report.findings.as_slice()
        else {
            panic!("expected one comment, got {:?}", report.findings);
        };
        assert_eq!(text, "Zu teuer für März");
        assert_eq!(author.as_deref(), Some("Erika Muster"));
        assert!(is_at_annotation(place, 2), "got {place:?}");
    }

    #[test]
    fn when_it_belongs_to_a_highlight_then_it_is_found() {
        let report = check(build(vec![page_with("Highlight", "Really?")]));

        assert_eq!(report.findings.len(), 1);
    }
}

/// Pages with annotations that hold no comment.
mod given_no_comment {
    use super::*;

    #[test]
    fn when_a_highlight_has_no_text_then_nothing_is_found() {
        assert_eq!(check(build(vec![page_with("Highlight", "")])).findings, []);
    }

    #[test]
    fn when_a_link_describes_itself_then_nothing_is_found() {
        assert_eq!(
            check(build(vec![page_with("Link", "To the shop")])).findings,
            []
        );
    }

    #[test]
    fn when_the_text_is_written_on_the_page_then_nothing_is_found() {
        assert_eq!(
            check(build(vec![page_with("FreeText", "Paid")])).findings,
            []
        );
    }
}

/// Documents with other files inside.
mod given_attached_files {
    use super::*;

    /// Returns the names and places of the attached files.
    fn attached(report: Report) -> Vec<(Option<String>, Place)> {
        report
            .findings
            .into_iter()
            .filter_map(|finding| match finding {
                Finding::AttachedFile { name, place, .. } => Some((name, place)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn when_they_belong_to_the_document_then_all_are_found() {
        let content = Document::new(vec![Page::new()])
            .attach("Preise für März.xlsx")
            .attach("offer.docx")
            .build();

        assert_eq!(
            attached(check(content)),
            [
                (Some("Preise für März.xlsx".to_owned()), Place::Document),
                (Some("offer.docx".to_owned()), Place::Document),
            ]
        );
    }

    #[test]
    fn when_one_hangs_on_a_page_then_its_place_is_found() {
        let page = Page::new().annotation(Annotation::File(AREA, "price.xlsx"));

        let files = attached(check(build(vec![page])));

        let [(name, place)] = files.as_slice() else {
            panic!("expected one file, got {files:?}");
        };
        assert_eq!(name.as_deref(), Some("price.xlsx"));
        assert!(is_at_annotation(place, 1), "got {place:?}");
    }

    #[test]
    fn when_the_list_of_files_leads_back_to_itself_then_the_check_still_ends() {
        let content = Document::new(vec![Page::new()])
            .attach("price.xlsx")
            .with_endless_file_list()
            .build();

        assert_eq!(attached(check(content)).len(), 1);
    }
}

/// A document without anything besides its pages.
mod given_a_plain_document {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_all_checks_are_named() {
        let report = check(build(vec![Page::new().text(72.0, 700.0, "Offer")]));

        assert_eq!(report.findings, []);
        assert_eq!(
            report.checked,
            [
                CheckId::CoveredText,
                CheckId::HiddenLayers,
                CheckId::Comments,
                CheckId::AttachedFiles,
                CheckId::Properties,
                CheckId::EmbeddedFiles
            ]
        );
    }
}
