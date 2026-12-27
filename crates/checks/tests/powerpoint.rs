//! Tests what is found in PowerPoint presentations.

use checks::{
    CheckError, CheckId, Concealment, FileKind, Finding, Gap, Place, PropertyName, Report,
    Severity, check_bytes,
};
use proptest::prelude::*;
use test_files::powerpoint::{
    Presentation, SLIDE_SIZE, graphic, group, picture, placeholder, text_body, text_box,
};

/// A place on the slide.
const ON_SLIDE: [i64; 4] = [1_000_000, 1_000_000, 2_000_000, 500_000];

/// A place left of the slide.
const BESIDE: [i64; 4] = [-3_000_000, 1_000_000, 2_000_000, 500_000];

/// Checks a presentation.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(presentation: Presentation) -> Report {
    check_bytes(presentation.build()).expect("the presentation is valid")
}

/// Returns a presentation with one visible slide that has the title "Offer" and these objects.
fn slide(objects: &str) -> Presentation {
    Presentation::default().slide(&(placeholder("title", "Offer") + objects))
}

/// Returns a place on the slide of [`slide`].
fn on_slide(object: Option<&str>) -> Place {
    Place::Slide {
        number: 1,
        title: Some("Offer".to_owned()),
        object: object.map(str::to_owned),
    }
}

/// Returns the finding for an object with this name.
fn concealed(name: &str, text: Option<&str>, reason: Concealment, severity: Severity) -> Finding {
    Finding::HiddenObject {
        text: text.map(str::to_owned),
        reason,
        severity,
        place: on_slide(Some(name)),
    }
}

/// Presentations with slides that are left out of the show.
mod given_hidden_slides {
    use super::*;

    #[test]
    fn when_one_has_text_then_it_is_found_with_its_number_and_title() {
        let objects = placeholder("title", "Margin")
            + &placeholder("body", "It is 42 percent")
            + &placeholder("sldNum", "2");

        let report = check(slide("").hidden_slide(&objects));

        assert_eq!(
            report.findings,
            [Finding::HiddenSlide {
                text: Some("Margin\nIt is 42 percent".to_owned()),
                severity: Severity::High,
                place: Place::Slide {
                    number: 2,
                    title: Some("Margin".to_owned()),
                    object: None,
                },
            }]
        );
    }

    #[test]
    fn when_one_only_has_an_image_then_it_is_found_without_text() {
        let report = check(Presentation::default().hidden_slide(&picture("Photo", "", ON_SLIDE)));

        assert_eq!(
            report.findings,
            [Finding::HiddenSlide {
                text: None,
                severity: Severity::Medium,
                place: Place::Slide {
                    number: 1,
                    title: None,
                    object: None,
                },
            }]
        );
    }

    #[test]
    fn when_one_has_hidden_objects_too_then_only_the_slide_is_found() {
        let object = text_box("Old price", "hidden='1'", ON_SLIDE, "900");

        let report = check(Presentation::default().hidden_slide(&object));

        assert_eq!(report.findings.len(), 1);
    }
}

/// Slides with objects that someone switched off.
mod given_hidden_objects {
    use super::*;

    #[test]
    fn when_one_has_text_then_it_is_found_with_its_name() {
        let report = check(slide(&text_box(
            "Old price",
            "hidden='1'",
            ON_SLIDE,
            "It costs\n900",
        )));

        assert_eq!(
            report.findings,
            [concealed(
                "Old price",
                Some("It costs\n900"),
                Concealment::Hidden,
                Severity::High
            )]
        );
    }

    #[test]
    fn when_it_is_a_table_then_the_text_of_its_cells_is_found() {
        let cells = format!(
            "<a:tbl><a:tr><a:tc>{}</a:tc><a:tc>{}</a:tc></a:tr></a:tbl>",
            text_body("Purchase"),
            text_body("700")
        );

        let report = check(slide(&graphic("Table 1", "hidden='true'", "table", &cells)));

        assert_eq!(
            report.findings,
            [concealed(
                "Table 1",
                Some("Purchase\n700"),
                Concealment::Hidden,
                Severity::High
            )]
        );
    }

    #[test]
    fn when_they_are_images_and_charts_then_their_description_is_shown() {
        let report = check(slide(
            &(picture("Photo", "hidden='1' descr='Our stock'", ON_SLIDE)
                + &graphic("Chart 2", "hidden='1'", "chart", "")),
        ));

        assert_eq!(
            report.findings,
            [
                concealed(
                    "Photo",
                    Some("Our stock"),
                    Concealment::Hidden,
                    Severity::Medium
                ),
                concealed("Chart 2", None, Concealment::Hidden, Severity::Medium),
            ]
        );
    }

    #[test]
    fn when_a_group_is_hidden_then_it_is_one_finding_with_all_texts() {
        let objects = text_box("A", "", ON_SLIDE, "Purchase")
            + &text_box("B", "hidden='1'", BESIDE, "700")
            + &picture("Photo", "", ON_SLIDE);

        let report = check(slide(&group("hidden='1'", ON_SLIDE, ON_SLIDE, &objects)));

        assert_eq!(
            report.findings,
            [concealed(
                "Group",
                Some("Purchase\n700"),
                Concealment::Hidden,
                Severity::High
            )]
        );
    }

    #[test]
    fn when_they_show_nothing_or_hold_data_of_an_add_in_then_nothing_is_found() {
        let copy = format!(
            "<mc:AlternateContent><mc:Choice Requires='v'><p:oleObj/></mc:Choice><mc:Fallback><p:oleObj>{}</p:oleObj>\
             </mc:Fallback></mc:AlternateContent>",
            picture("Preview", "", ON_SLIDE)
        );
        let inside = picture("Preview", "", ON_SLIDE);

        let report = check(slide(
            &(text_box("Box", "hidden='1'", ON_SLIDE, "")
                + &graphic("Data", "hidden='1'", "ole", &copy)
                + &graphic("Data", "hidden='1'", "ole", &inside)
                + &graphic("Table", "hidden='1'", "table", "")),
        ));

        assert_eq!(report.findings, []);
    }
}

/// Slides with objects outside of what people see.
mod given_objects_beside_a_slide {
    use super::*;

    #[test]
    fn when_no_part_of_them_is_on_the_slide_then_they_are_found() {
        let (width, height) = SLIDE_SIZE;
        let objects = [
            ("Left", BESIDE),
            ("Right", [width, 0, 100, 100]),
            ("Above", [0, -100, 100, 100]),
            ("Below", [0, height, 100, 100]),
        ]
        .map(|(name, area)| text_box(name, "", area, "Ask Erika"))
        .concat();

        let report = check(slide(&objects));

        assert_eq!(
            report.findings,
            ["Left", "Right", "Above", "Below"].map(|name| concealed(
                name,
                Some("Ask Erika"),
                Concealment::BesideSlide,
                Severity::Medium
            ))
        );
    }

    #[test]
    fn when_only_a_part_is_outside_then_nothing_is_found() {
        let report = check(slide(&text_box(
            "Edge",
            "",
            [-1_999_999, 0, 2_000_000, 100],
            "Shown",
        )));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_a_turned_one_reaches_into_the_slide_then_nothing_is_found() {
        // Its frame ends left of the slide, but it is long and stands upright above it
        let object = text_box("Turned", "", [-3000, 5000, 100, 9000], "Shown")
            .replace("<a:xfrm>", "<a:xfrm rot='5400000'>");

        let report = check(slide(&object));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_the_title_is_there_for_screen_readers_then_nothing_is_found() {
        let title = text_box("Title", "", BESIDE, "Offer")
            .replace("<p:nvPr/>", "<p:nvPr><p:ph type='title'/></p:nvPr>");

        let report = check(Presentation::default().slide(&title));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_they_are_in_a_group_then_the_measures_of_the_group_count() {
        // The group shows its area at half the size and starts at 1000
        let objects = text_box("Inside", "", [4000, 0, 1000, 1000], "Shown")
            + &text_box("Outside", "", [-9000, 0, 1000, 1000], "Ask Erika");

        let report = check(slide(&group(
            "",
            [1000, 1000, 5000, 5000],
            [0, 0, 10_000, 10_000],
            &objects,
        )));

        assert_eq!(
            report.findings,
            [concealed(
                "Outside",
                Some("Ask Erika"),
                Concealment::BesideSlide,
                Severity::Medium
            )]
        );
    }
}

/// Slides with notes for the speaker.
mod given_speaker_notes {
    use super::*;

    #[test]
    fn when_they_have_text_then_it_is_found_without_the_number_of_the_page() {
        let notes =
            placeholder("body", "Never go below 800\nAsk Erika") + &placeholder("sldNum", "1");

        let report = check(slide("").notes(&notes));

        assert_eq!(
            report.findings,
            [Finding::SpeakerNotes {
                text: "Never go below 800\nAsk Erika".to_owned(),
                severity: Severity::Medium,
                place: on_slide(None),
            }]
        );
    }

    #[test]
    fn when_they_are_empty_then_nothing_is_found() {
        let notes = placeholder("body", "") + &placeholder("sldNum", "1");

        assert_eq!(check(slide("").notes(&notes)).findings, []);
    }
}

/// Slides with comments.
mod given_comments {
    use super::*;

    /// Returns the finding for a comment.
    fn comment(text: &str, author: Option<&str>) -> Finding {
        Finding::Comment {
            text: text.to_owned(),
            author: author.map(str::to_owned),
            severity: Severity::Medium,
            place: on_slide(None),
        }
    }

    #[test]
    fn when_an_old_version_wrote_them_then_they_are_found_with_their_authors() {
        let report = check(
            slide("")
                .comments(
                    "<p:cm authorId='0' idx='1'><p:pos x='1' y='1'/><p:text>Too cheap?</p:text></p:cm>\
                     <p:cm authorId='7' idx='2'><p:text>No</p:text></p:cm>",
                )
                .comment_authors("<p:cmAuthor id='0' name='Erika Muster' initials='EM'/>"),
        );

        assert_eq!(
            report.findings,
            [
                comment("Too cheap?", Some("Erika Muster")),
                comment("No", None)
            ]
        );
    }

    #[test]
    fn when_a_new_version_wrote_them_then_answers_come_after_the_comment() {
        let text = |text| text_body(text).replace("p:txBody", "p188:txBody");
        let report = check(
            slide("")
                .threads(&format!(
                    "<p188:cm id='{{1}}' authorId='{{A}}'><p188:replyLst><p188:reply authorId='{{B}}'>{}</p188:reply>\
                     </p188:replyLst>{}</p188:cm>",
                    text("We do"),
                    text("Who pays\nthis?")
                ))
                .authors(
                    "<p188:author id='{A}' name='Erika Muster'/><p188:author id='{B}' name='Max Muster'/>",
                ),
        );

        assert_eq!(
            report.findings,
            [
                comment("Who pays\nthis?", Some("Erika Muster")),
                comment("We do", Some("Max Muster"))
            ]
        );
    }
}

/// Slides that lead to other places.
mod given_links {
    use super::*;

    #[test]
    fn when_they_lead_to_files_then_each_is_found_once_and_websites_are_not() {
        let report = check(
            slide("")
                .link("hyperlink", "https://example.com/")
                .link("hyperlink", "mailto:erika@example.com")
                .link("hyperlink", "file:///C:/Users/erika/Plan.docx")
                .link("hyperlink", "file:///C:/Users/erika/Plan.docx")
                .link("image", "file:///Z:/Stock.png"),
        );

        assert_eq!(
            report.findings,
            ["file:///C:/Users/erika/Plan.docx", "file:///Z:/Stock.png"].map(|target| {
                Finding::ExternalLink {
                    target: target.to_owned(),
                    severity: Severity::Medium,
                    place: on_slide(None),
                }
            })
        );
    }
}

/// Presentations with properties.
mod given_properties {
    use super::*;

    #[test]
    fn when_they_are_checked_then_the_author_is_found() {
        let report = check(slide("").core("<dc:creator>Erika Muster</dc:creator>"));

        assert_eq!(
            report.findings,
            [Finding::Property {
                name: PropertyName::Author,
                value: "Erika Muster".to_owned(),
                severity: Severity::Medium,
                place: Place::Document,
            }]
        );
    }
}

/// A presentation in which people see everything.
mod given_a_plain_presentation {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_all_checks_are_named() {
        let report = check(slide(
            &(text_box("Text", "", ON_SLIDE, "Shown") + &picture("Photo", "", ON_SLIDE)),
        ));

        assert_eq!(report.file_kind, FileKind::PowerPoint);
        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, []);
        assert_eq!(
            report.checked,
            [
                CheckId::HiddenSlides,
                CheckId::HiddenObjects,
                CheckId::SpeakerNotes,
                CheckId::Comments,
                CheckId::ExternalLinks,
                CheckId::Properties,
                CheckId::EmbeddedFiles
            ]
        );
    }

    #[test]
    fn when_it_holds_more_than_slides_then_the_report_says_that_nobody_looked_at_it() {
        let report = check(
            slide("")
                .file("ppt/media/image1.png")
                .file("ppt/embeddings/sheet1.xlsx")
                .file("docProps/thumbnail.jpeg"),
        );

        assert_eq!(
            report.not_checked,
            [Gap::TextInImages, Gap::Preview, Gap::EmbeddedFiles]
        );
    }
}

/// Files that can't be read.
mod given_a_damaged_presentation {
    use super::*;

    #[test]
    fn when_a_slide_is_cut_off_then_it_is_damaged() {
        let result = check_bytes(slide("<p:sp><p:nvSpPr>").build());

        assert!(matches!(result, Err(CheckError::Damaged(_))));
    }

    #[test]
    fn when_numbers_make_no_sense_then_the_text_is_still_not_reported() {
        let object = text_box("Text", "", ON_SLIDE, "Shown").replace("1000000", "far away");

        assert_eq!(check(slide(&object)).findings, []);
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20)
        ) {
            let mut content = slide(&text_box("Old price", "hidden='1'", BESIDE, "900"))
                .notes(&placeholder("body", "Ask Erika"))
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
