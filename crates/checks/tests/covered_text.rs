//! Tests which text counts as covered.

use checks::{Cover, Finding, Gap, PageArea, Place, Report, Severity, check_bytes};
use test_files::pdf::{Annotation, Box, Document, Page, build};
use test_files::pdf_writer::types::{ColorSpaceOperand, LineCapStyle};
use test_files::pdf_writer::{Name, Str};

/// The covered text in most tests.
const NAME: &str = "Erika Muster";

/// An area around [`NAME`] as [`page_with_name`] writes it.
const OVER_NAME: Box = [70.0, 696.0, 80.0, 14.0];

/// An area of almost the whole page.
const OVER_PAGE: Box = [0.0, 0.0, 595.0, 842.0];

/// Returns a page with one line of text.
fn page_with_name() -> Page {
    Page::new().text(72.0, 700.0, NAME)
}

/// Checks a document with this page.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(page: Page) -> Report {
    check_bytes(build(vec![page])).expect("the document is valid")
}

/// Returns the covered text on this page and what covers it.
fn covered(page: Page) -> Vec<(String, Cover)> {
    check(page)
        .findings
        .into_iter()
        .filter_map(|finding| match finding {
            Finding::CoveredText { text, cover, .. } => Some((text, cover)),
            _ => None,
        })
        .collect()
}

/// Returns the finding of [`NAME`] under this cover.
fn name_under(cover: Cover) -> Vec<(String, Cover)> {
    vec![(NAME.to_owned(), cover)]
}

/// Fills an area with one of the patterns of the test files.
fn filled_with(page: Page, pattern: &str, [x, y, width, height]: Box) -> Page {
    page.paint(|content| {
        content.set_fill_color_space(ColorSpaceOperand::Pattern);
        content.set_fill_pattern(None, Name(pattern.as_bytes()));
        content.rect(x, y, width, height).fill_nonzero();
    })
}

/// Text with something dark on top.
mod given_text_under_a_dark_shape {
    use super::*;

    #[test]
    fn when_a_bar_lies_on_it_then_text_and_place_are_found() {
        let report = check(page_with_name().bar(OVER_NAME, 0.0));

        let [
            Finding::CoveredText {
                text,
                cover,
                severity,
                place: Place::Page { page, area, .. },
            },
        ] = report.findings.as_slice()
        else {
            panic!("expected one finding, got {:?}", report.findings);
        };
        assert_eq!(text, NAME);
        assert_eq!(*cover, Cover::DarkShape);
        assert_eq!(*severity, Severity::High);
        assert_eq!(*page, 1);
        assert_near(area, 25.4, 47.0);
    }

    #[test]
    fn when_the_page_is_turned_then_the_place_is_where_viewers_show_it() {
        let report = check(page_with_name().bar(OVER_NAME, 0.0).rotated(90));

        let [
            Finding::CoveredText {
                place: Place::Page { area, .. },
                ..
            },
        ] = report.findings.as_slice()
        else {
            panic!("expected one finding, got {:?}", report.findings);
        };
        assert_near(area, 246.9, 25.4);
        assert!(area.height > area.width);
    }

    #[test]
    fn when_the_bar_is_a_thick_line_then_it_is_found() {
        let page = page_with_name().paint(|content| {
            content.set_line_width(16.0);
            content.set_line_cap(LineCapStyle::ButtCap);
            content.move_to(70.0, 703.0).line_to(150.0, 703.0).stroke();
        });

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_a_black_highlighter_marks_it_then_it_is_found() {
        let page = page_with_name().paint(|content| {
            content.set_parameters(Name(b"Highlighter"));
            content.rect(70.0, 696.0, 80.0, 14.0).fill_nonzero();
        });

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_the_bar_is_an_annotation_then_it_is_found() {
        let page = page_with_name().annotation(Annotation::Square(OVER_NAME, 0.0));

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_two_bars_cover_it_together_then_it_is_one_finding() {
        let page = page_with_name()
            .bar([70.0, 703.0, 80.0, 8.0], 0.0)
            .bar([70.0, 696.0, 80.0, 8.0], 0.0);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_the_bar_covers_one_word_then_only_this_word_is_found() {
        let page = Page::new()
            .text(72.0, 700.0, "IBAN DE00 1234 is secret")
            .bar([102.0, 696.0, 62.0, 14.0], 0.0);

        assert_eq!(covered(page), [("DE00 1234".to_owned(), Cover::DarkShape)]);
    }

    #[test]
    fn when_two_lines_are_covered_then_each_is_a_finding() {
        let page = page_with_name()
            .text(72.0, 680.0, "Musterweg 1")
            .bar([70.0, 670.0, 100.0, 45.0], 0.0);

        assert_eq!(
            covered(page),
            [
                (NAME.to_owned(), Cover::DarkShape),
                ("Musterweg 1".to_owned(), Cover::DarkShape)
            ]
        );
    }

    #[test]
    fn when_text_recognition_added_it_to_a_scan_then_it_is_found() {
        let page = Page::new()
            .image("Photo", OVER_PAGE)
            .invisible_text(72.0, 700.0, NAME)
            .bar(OVER_NAME, 0.0);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_the_letters_are_painted_twice_then_it_is_one_finding() {
        let page = page_with_name().text(72.2, 700.0, NAME).bar(OVER_NAME, 0.0);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_a_stencil_is_filled_with_black_then_it_counts_as_a_dark_bar() {
        assert_eq!(
            covered(page_with_name().image("Stencil", OVER_NAME)),
            name_under(Cover::DarkShape)
        );
    }

    #[test]
    fn when_the_bar_is_in_an_opaque_group_then_it_is_found() {
        assert_eq!(
            covered(page_with_name().image("Group", OVER_NAME)),
            name_under(Cover::DarkShape)
        );
    }

    #[test]
    fn when_only_a_part_of_the_page_is_shown_then_the_place_is_measured_from_it() {
        let report = check(
            page_with_name()
                .bar(OVER_NAME, 0.0)
                .cropped([50.0, 500.0, 300.0, 300.0]),
        );

        let [
            Finding::CoveredText {
                place: Place::Page { area, .. },
                ..
            },
        ] = report.findings.as_slice()
        else {
            panic!("expected one finding, got {:?}", report.findings);
        };
        assert_near(area, 7.8, 32.2);
    }

    #[test]
    fn when_the_text_is_tilted_then_it_is_one_line() {
        let page = Page::new()
            .paint(|content| {
                let (sin, cos) = 0.5_f32.sin_cos();
                content.begin_text();
                content.set_font(Name(b"Text"), 12.0);
                content.set_text_matrix([cos, sin, -sin, cos, 72.0, 600.0]);
                content.show(Str(NAME.as_bytes()));
                content.end_text();
            })
            .bar([60.0, 590.0, 100.0, 70.0], 0.0);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_words_are_apart_without_a_space_in_the_file_then_there_is_one_in_the_text() {
        let page = Page::new()
            .paint(|content| {
                content.begin_text();
                content.set_font(Name(b"Text"), 12.0);
                content.next_line(72.0, 700.0);
                content
                    .show_positioned()
                    .items()
                    .show(Str(b"Erika"))
                    .adjust(-300.0)
                    .show(Str(b"Mu"))
                    .adjust(20.0)
                    .show(Str(b"ster"));
                content.end_text();
            })
            .bar(OVER_NAME, 0.0);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_the_document_has_several_pages_then_the_page_is_named() {
        let pages = vec![
            Page::new(),
            page_with_name(),
            page_with_name().bar(OVER_NAME, 0.0),
        ];

        let report = check_bytes(build(pages)).unwrap();

        assert!(matches!(
            report.findings.as_slice(),
            [Finding::CoveredText {
                place: Place::Page { page: 3, .. },
                ..
            }]
        ));
    }

    #[test]
    fn when_another_text_is_under_a_white_box_then_the_dark_bar_comes_first() {
        let page = page_with_name()
            .bar(OVER_NAME, 1.0)
            .text(72.0, 600.0, "Musterweg 1")
            .bar([70.0, 596.0, 80.0, 14.0], 0.0);

        assert_eq!(
            covered(page),
            [
                ("Musterweg 1".to_owned(), Cover::DarkShape),
                (NAME.to_owned(), Cover::LightShape)
            ]
        );
    }

    /// Asserts that an area starts near this place, in millimetres.
    #[track_caller]
    fn assert_near(area: &PageArea, left: f64, top: f64) {
        assert!(
            (area.left - left).abs() < 1.0 && (area.top - top).abs() < 1.0,
            "expected {left} and {top}, got {area:?}"
        );
    }
}

/// Text with something else on top.
mod given_text_under_another_cover {
    use super::*;

    #[test]
    fn when_a_white_box_lies_on_it_then_it_matters_less() {
        let report = check(page_with_name().bar(OVER_NAME, 1.0));

        assert!(matches!(
            report.findings.as_slice(),
            [Finding::CoveredText {
                cover: Cover::LightShape,
                severity: Severity::Medium,
                ..
            }]
        ));
    }

    #[test]
    fn when_an_image_lies_on_it_then_it_is_found() {
        let page = page_with_name().image("Photo", OVER_NAME);

        assert_eq!(covered(page), name_under(Cover::Image));
    }

    #[test]
    fn when_a_black_image_lies_on_it_then_it_counts_as_a_dark_bar() {
        let page = page_with_name().image("Black", OVER_NAME);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_a_gradient_lies_on_it_then_it_is_found() {
        let page = filled_with(page_with_name(), "Gradient", OVER_NAME);

        assert_eq!(covered(page), name_under(Cover::LightShape));
    }

    #[test]
    fn when_parts_of_a_line_are_marked_for_removal_then_only_they_are_found() {
        let page = Page::new()
            .text(72.0, 700.0, "Erika")
            .text(120.0, 700.0, "lives in")
            .text(180.0, 700.0, "Musterstadt")
            .annotation(Annotation::RedactParts(
                [70.0, 696.0, 190.0, 14.0],
                [[70.0, 696.0, 32.0, 14.0], [178.0, 696.0, 80.0, 14.0]],
            ));

        assert_eq!(
            covered(page),
            [
                ("Erika".to_owned(), Cover::RedactionMark),
                ("Musterstadt".to_owned(), Cover::RedactionMark)
            ]
        );
    }

    #[test]
    fn when_it_is_only_marked_for_removal_then_it_is_found() {
        let page = page_with_name().annotation(Annotation::Redact(OVER_NAME));

        assert_eq!(covered(page), name_under(Cover::RedactionMark));
    }
}

/// Text that can't be told apart from what is behind it.
mod given_text_in_the_colour_of_its_background {
    use super::*;

    #[test]
    fn when_both_are_black_then_it_counts_as_a_dark_bar() {
        let page = Page::new().bar(OVER_NAME, 0.0).text(72.0, 700.0, NAME);

        assert_eq!(covered(page), name_under(Cover::DarkShape));
    }

    #[test]
    fn when_both_are_white_then_it_matters_less() {
        let report = check(white_name_on(Page::new()));

        assert!(matches!(
            report.findings.as_slice(),
            [Finding::CoveredText {
                cover: Cover::SameColor,
                severity: Severity::Medium,
                ..
            }]
        ));
    }

    #[test]
    fn when_a_dark_shape_is_in_between_then_nothing_is_found() {
        assert_eq!(covered(white_name_on(Page::new().bar(OVER_NAME, 0.0))), []);
    }

    #[test]
    fn when_an_image_is_in_between_then_nothing_is_found() {
        assert_eq!(
            covered(white_name_on(Page::new().image("Photo", OVER_NAME))),
            []
        );
    }

    #[test]
    fn when_a_half_transparent_shape_is_in_between_then_nothing_is_found() {
        let page = Page::new().paint(|content| {
            content.set_parameters(Name(b"HalfOpaque"));
            content.rect(70.0, 696.0, 80.0, 14.0).fill_nonzero();
        });

        assert_eq!(covered(white_name_on(page)), []);
    }

    #[test]
    fn when_it_lies_on_its_own_shadow_then_nothing_is_found() {
        assert_eq!(
            covered(white_name_on(Page::new().text(73.0, 699.0, NAME))),
            []
        );
    }

    #[test]
    fn when_the_dark_shape_was_cut_off_before_it_then_it_is_found() {
        let page = Page::new().paint(|content| {
            content.rect(300.0, 696.0, 80.0, 14.0);
            content.clip_nonzero().end_path();
            content.rect(0.0, 690.0, 595.0, 30.0).fill_nonzero();
        });

        assert_eq!(covered(white_name_on(page)), name_under(Cover::SameColor));
    }

    /// Writes [`NAME`] in white on top of a page.
    fn white_name_on(page: Page) -> Page {
        page.colored_text(72.0, 700.0, NAME, 1.0)
    }
}

/// Text that viewers show, although something is near it.
mod given_visible_text {
    use super::*;

    /// Asserts that nothing on this page counts as covered.
    #[track_caller]
    fn assert_nothing_found(page: Page) {
        assert_eq!(covered(page), []);
    }

    #[test]
    fn when_nothing_lies_on_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name());
    }

    #[test]
    fn when_a_dark_background_was_painted_before_it_then_nothing_is_found() {
        assert_nothing_found(
            Page::new()
                .bar(OVER_NAME, 0.0)
                .colored_text(72.0, 700.0, NAME, 1.0),
        );
    }

    #[test]
    fn when_a_yellow_highlighter_marks_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.set_parameters(Name(b"Highlighter"));
            content.set_fill_rgb(1.0, 0.9, 0.0);
            content.rect(70.0, 696.0, 80.0, 14.0).fill_nonzero();
        }));
    }

    #[test]
    fn when_a_bar_lets_it_shine_through_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.set_parameters(Name(b"HalfOpaque"));
            content.rect(70.0, 696.0, 80.0, 14.0).fill_nonzero();
        }));
    }

    #[test]
    fn when_a_transparent_image_lies_on_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().image("SeeThrough", OVER_NAME));
    }

    #[test]
    fn when_a_pattern_with_gaps_lies_on_it_then_nothing_is_found() {
        assert_nothing_found(filled_with(page_with_name(), "Stripes", OVER_NAME));
    }

    #[test]
    fn when_a_half_transparent_group_lies_on_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.set_parameters(Name(b"HalfOpaque"));
            content.transform([80.0, 0.0, 0.0, 14.0, 70.0, 696.0]);
            content.x_object(Name(b"Group"));
        }));
    }

    #[test]
    fn when_a_bar_with_a_soft_mask_lies_on_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.set_parameters(Name(b"Masked"));
            content.rect(70.0, 696.0, 80.0, 14.0).fill_nonzero();
        }));
    }

    #[test]
    fn when_white_letters_lie_on_a_gradient_then_nothing_is_found() {
        assert_nothing_found(
            filled_with(Page::new(), "Gradient", OVER_NAME).colored_text(72.0, 700.0, NAME, 1.0),
        );
    }

    #[test]
    fn when_a_thin_line_runs_through_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.move_to(70.0, 704.0).line_to(150.0, 704.0).stroke();
        }));
    }

    #[test]
    fn when_a_frame_is_around_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.rect(60.0, 680.0, 120.0, 50.0);
            content.rect(66.0, 690.0, 100.0, 30.0);
            content.fill_even_odd();
        }));
    }

    #[test]
    fn when_a_bar_only_touches_its_lower_half_then_nothing_is_found() {
        assert_nothing_found(page_with_name().bar([70.0, 696.0, 80.0, 7.0], 0.0));
    }

    #[test]
    fn when_a_bar_is_cut_off_before_it_then_nothing_is_found() {
        assert_nothing_found(page_with_name().paint(|content| {
            content.rect(300.0, 696.0, 80.0, 14.0);
            content.clip_nonzero().end_path();
            content.rect(0.0, 690.0, 595.0, 30.0).fill_nonzero();
        }));
    }

    #[test]
    fn when_it_is_painted_again_on_top_then_nothing_is_found() {
        assert_nothing_found(page_with_name().bar(OVER_NAME, 1.0).text(72.0, 700.0, NAME));
    }
}

/// A scanned page with the text that text recognition found in it.
mod given_a_scan_with_recognised_text {
    use super::*;

    #[test]
    fn when_the_image_lies_on_the_text_then_only_the_gap_is_named() {
        let report = check(
            Page::new()
                .invisible_text(72.0, 700.0, NAME)
                .image("Photo", OVER_PAGE),
        );

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::TextInImages]);
    }
}

/// Documents with something that the check can't look at.
mod given_a_document_with_a_gap {
    use super::*;

    #[test]
    fn when_it_has_layers_then_they_are_named() {
        let report =
            check_bytes(Document::new(vec![page_with_name()]).with_layer().build()).unwrap();

        assert_eq!(report.not_checked, [Gap::HiddenLayers]);
    }

    #[test]
    fn when_a_font_cant_be_read_then_it_is_named_and_other_text_is_still_checked() {
        let report = check(page_with_name().bar(OVER_NAME, 0.0).paint(|content| {
            content.begin_text();
            content.set_font(Name(b"Broken"), 12.0);
            content.next_line(72.0, 600.0);
            content.show(Str(b"Musterweg 1"));
            content.end_text();
        }));

        assert_eq!(report.not_checked, [Gap::UnreadableFonts]);
        assert_eq!(report.findings.len(), 1);
    }

    #[test]
    fn when_it_has_none_then_nothing_is_named() {
        assert_eq!(check(page_with_name()).not_checked, []);
    }
}
