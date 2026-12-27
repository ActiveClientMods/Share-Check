//! Tests that what is on hidden layers of a PDF is found.

use checks::{CheckId, Finding, Gap, Place, Report, Severity, check_bytes};
use proptest::prelude::*;
use test_files::pdf::{Document, Page};

/// Checks a document.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(document: Document) -> Report {
    check_bytes(document.build()).expect("the document is valid")
}

/// Returns a page with a price for everyone and one on the first layer.
fn page_with_two_prices() -> Page {
    Page::new()
        .text(72.0, 700.0, "Price for you: 900")
        .on_layer(0, |page| page.text(72.0, 600.0, "Lowest price: 700"))
}

/// Returns the number of the page, the names of the layers and the text of each finding.
fn hidden(report: &Report) -> Vec<(u32, Vec<&str>, Option<&str>)> {
    report
        .findings
        .iter()
        .map(|finding| match finding {
            Finding::HiddenLayer {
                names,
                text,
                place: Place::Page { page, .. },
                ..
            } => (
                *page,
                names.iter().map(String::as_str).collect(),
                text.as_deref(),
            ),
            _ => (0, Vec::new(), None),
        })
        .collect()
}

/// Documents with something on a layer that is switched off.
mod given_a_hidden_layer {
    use super::*;

    #[test]
    fn when_it_has_text_then_the_text_its_layer_and_its_place_are_found() {
        let report = check(Document::new(vec![page_with_two_prices()]).layer("Internal", false));

        let [
            Finding::HiddenLayer {
                names,
                text: Some(text),
                severity: Severity::High,
                place: Place::Page { page: 1, area, .. },
            },
        ] = report.findings.as_slice()
        else {
            unreachable!("there is one finding: {:?}", report.findings);
        };
        assert_eq!(names, &["Internal"]);
        assert_eq!(text, "Lowest price: 700");
        // The baseline is 242 points below the upper edge, which are 85 millimetres
        assert!((25.0..26.5).contains(&area.left));
        assert!((80.0..85.0).contains(&area.top));
        assert!(report.checked.contains(&CheckId::HiddenLayers));
        assert_eq!(report.not_checked, []);
    }

    #[test]
    fn when_layers_are_off_unless_named_then_only_the_hidden_one_is_found() {
        let page = page_with_two_prices().on_layer(1, |page| page.text(72.0, 500.0, "Terms"));
        let report = check(
            Document::new(vec![page])
                .layer("Internal", false)
                .layer("Terms", true)
                .with_layers_off(),
        );

        assert_eq!(
            hidden(&report),
            [(1, vec!["Internal"], Some("Lowest price: 700"))]
        );
    }

    #[test]
    fn when_only_some_pages_use_it_then_only_they_are_found() {
        let report = check(
            Document::new(vec![
                Page::new().text(72.0, 700.0, "Cover"),
                page_with_two_prices(),
            ])
            .layer("Internal", false),
        );

        assert_eq!(
            hidden(&report),
            [(2, vec!["Internal"], Some("Lowest price: 700"))]
        );
    }

    #[test]
    fn when_it_has_several_lines_then_they_are_one_finding() {
        let page = Page::new().on_layer(0, |page| {
            page.text(72.0, 700.0, "First line")
                .text(72.0, 650.0, "Second line")
        });
        let report = check(Document::new(vec![page]).layer("Internal", false));

        assert_eq!(
            hidden(&report),
            [(1, vec!["Internal"], Some("First line\nSecond line"))]
        );
    }

    #[test]
    fn when_it_has_only_an_image_then_it_is_found_and_its_text_is_not_checked() {
        let page = Page::new().on_layer(0, |page| page.image("Photo", [72.0, 500.0, 200.0, 100.0]));
        let report = check(Document::new(vec![page]).layer("Plan", false));

        assert_eq!(hidden(&report), [(1, vec!["Plan"], None)]);
        assert_eq!(report.findings[0].severity(), Severity::Medium);
        assert_eq!(report.not_checked, [Gap::TextInImages]);
    }

    #[test]
    fn when_text_is_covered_on_the_same_page_then_both_are_found() {
        let page = page_with_two_prices().bar([60.0, 690.0, 300.0, 30.0], 0.0);
        let report = check(Document::new(vec![page]).layer("Internal", false));

        assert_eq!(report.findings.len(), 2);
        assert!(report.findings.iter().any(|finding| matches!(
            finding,
            Finding::CoveredText { text, .. } if text == "Price for you: 900"
        )));
    }
}

/// Documents whose layers hide nothing.
mod given_layers_without_a_problem {
    use super::*;

    #[test]
    fn when_the_layer_is_switched_on_then_nothing_is_found() {
        let report = check(Document::new(vec![page_with_two_prices()]).layer("Internal", true));

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, []);
    }

    #[test]
    fn when_a_hidden_layer_is_empty_then_nothing_is_found() {
        let page = Page::new().text(72.0, 700.0, "Price for you: 900");
        let report = check(Document::new(vec![page]).layer("Internal", false));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_it_repeats_what_is_visible_there_then_nothing_is_found() {
        let page = Page::new()
            .text(72.0, 700.0, "Draft")
            .on_layer(0, |page| page.text(72.0, 700.0, "Draft"));
        let report = check(Document::new(vec![page]).layer("Internal", false));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_it_holds_the_text_of_a_text_recognition_then_nothing_is_found() {
        let page = Page::new().on_layer(0, |page| page.invisible_text(72.0, 700.0, "Scanned"));
        let report = check(Document::new(vec![page]).layer("Text", false));

        assert_eq!(report.findings, []);
    }
}

/// Documents whose layers can't be checked fully.
mod given_layers_that_cant_be_checked {
    use super::*;

    #[test]
    fn when_a_rule_shows_something_then_the_report_says_so() {
        let report = check(
            Document::new(vec![page_with_two_prices()])
                .layer("Internal", true)
                .with_layer_rule(),
        );

        assert_eq!(report.not_checked, [Gap::HiddenLayers]);
    }

    #[test]
    fn when_the_end_of_the_file_is_missing_then_the_report_says_so() {
        let mut content = Document::new(vec![page_with_two_prices()])
            .layer("Internal", false)
            .build();
        let end = content.len() - "startxref\n12345\n%%EOF".len();
        content.truncate(end);
        let report = check_bytes(content).expect("the rest of the file is readable");

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::HiddenLayers]);
    }

    #[test]
    fn when_the_document_may_be_encrypted_then_the_report_says_so() {
        let document = Document::new(vec![page_with_two_prices()])
            .layer("Internal", false)
            .info("Keywords", "/Encrypt");
        let report = check(document);

        assert_eq!(report.not_checked, [Gap::HiddenLayers]);
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..40)
        ) {
            let mut content = Document::new(vec![page_with_two_prices()])
                .layer("Internal", false)
                .build();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }
    }
}
