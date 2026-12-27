//! Tests what is found in Word documents.

use checks::{
    ChangeKind, CheckError, CheckId, FileKind, Finding, Gap, Place, PropertyName, Report, Severity,
    TextPart, check_bytes,
};
use proptest::prelude::*;
use test_files::word::Document;

/// A deleted, an added and a hidden text, with the words around them.
const CHANGES: &str = "<w:p><w:r><w:t xml:space='preserve'>It costs </w:t></w:r>\
    <w:del w:author='Erika Muster'><w:r><w:delText>900</w:delText></w:r><w:r><w:delText> euros</w:delText></w:r></w:del>\
    <w:ins w:author='Max Muster'><w:r><w:t>1200 euros</w:t></w:r></w:ins></w:p>";

/// Checks a document.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(document: Document) -> Report {
    check_bytes(document.build()).expect("the document is valid")
}

/// Returns a paragraph with this text and these properties of its look.
fn paragraph(look: &str, text: &str) -> String {
    format!("<w:p><w:r><w:rPr>{look}</w:rPr><w:t>{text}</w:t></w:r></w:p>")
}

/// Returns the hidden texts that were found.
fn hidden(report: &Report) -> Vec<&str> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::HiddenText { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// Returns the changes that were found.
fn changes(report: &Report) -> Vec<(ChangeKind, &str)> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::TrackedChange { change, text, .. } => Some((*change, text.as_str())),
            _ => None,
        })
        .collect()
}

/// Documents with changes that nobody accepted.
mod given_tracked_changes {
    use super::*;

    #[test]
    fn when_text_was_replaced_then_both_texts_are_found_and_the_deleted_one_comes_first() {
        let report = check(Document::new(CHANGES));

        let place = Place::Paragraph {
            part: TextPart::Body,
            number: 1,
            heading: None,
            excerpt: Some("It costs 1200 euros".to_owned()),
        };
        assert_eq!(
            report.findings,
            [
                Finding::TrackedChange {
                    text: "900 euros".to_owned(),
                    change: ChangeKind::Deleted,
                    author: Some("Erika Muster".to_owned()),
                    severity: Severity::High,
                    place: place.clone(),
                },
                Finding::TrackedChange {
                    text: "1200 euros".to_owned(),
                    change: ChangeKind::Inserted,
                    author: Some("Max Muster".to_owned()),
                    severity: Severity::Medium,
                    place,
                },
            ]
        );
    }

    #[test]
    fn when_text_was_moved_then_it_is_found_once() {
        let report = check(Document::new(
            "<w:p><w:moveFrom w:author='A'><w:r><w:t>Price</w:t></w:r></w:moveFrom></w:p>\
             <w:p><w:moveTo w:author='A'><w:r><w:t>Price</w:t></w:r></w:moveTo></w:p>",
        ));

        assert_eq!(changes(&report), [(ChangeKind::Moved, "Price")]);
    }

    #[test]
    fn when_only_the_look_or_an_empty_line_changed_then_nothing_is_found() {
        let report = check(Document::new(
            "<w:p><w:pPr><w:rPr><w:ins w:author='A'/></w:rPr></w:pPr><w:r><w:rPr><w:b/>\
             <w:rPrChange w:author='A'><w:rPr><w:vanish/></w:rPr></w:rPrChange></w:rPr><w:t>Bold</w:t></w:r></w:p>",
        ));

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_they_are_in_a_header_then_it_says_so() {
        let report = check(Document::new("").header(CHANGES));

        assert!(matches!(
            report.findings[0],
            Finding::TrackedChange {
                place: Place::Paragraph {
                    part: TextPart::Header,
                    ..
                },
                ..
            }
        ));
    }
}

/// Documents with text that is marked as hidden.
mod given_hidden_text {
    use super::*;

    #[test]
    fn when_the_text_says_so_then_it_is_found_with_the_heading_above_it() {
        let report = check(
            Document::new(&format!(
                "<w:p><w:pPr><w:pStyle w:val='H'/></w:pPr><w:r><w:t>Prices</w:t></w:r></w:p>{}",
                paragraph("<w:vanish/>", "We would take 800")
            ))
            .styles(
                "<w:style w:type='paragraph' w:styleId='H'><w:name w:val='heading 2'/></w:style>",
            ),
        );

        assert_eq!(
            report.findings,
            [Finding::HiddenText {
                text: "We would take 800".to_owned(),
                severity: Severity::High,
                place: Place::Paragraph {
                    part: TextPart::Body,
                    number: 2,
                    heading: Some("Prices".to_owned()),
                    excerpt: None,
                },
            }]
        );
    }

    #[test]
    fn when_its_style_or_one_below_it_says_so_then_it_is_found() {
        let report = check(
            Document::new(&format!(
                "{}<w:p><w:pPr><w:pStyle w:val='Note'/></w:pPr><w:r><w:t>By paragraph</w:t></w:r></w:p>",
                paragraph("<w:rStyle w:val='Secret'/>", "By letters")
            ))
            .styles(
                "<w:style w:type='character' w:styleId='Base'><w:rPr><w:vanish/></w:rPr></w:style>\
                 <w:style w:type='character' w:styleId='Secret'><w:basedOn w:val='Base'/></w:style>\
                 <w:style w:type='paragraph' w:styleId='Note'><w:rPr><w:vanish w:val='true'/></w:rPr></w:style>",
            ),
        );

        assert_eq!(hidden(&report), ["By letters", "By paragraph"]);
    }

    #[test]
    fn when_it_is_in_a_text_box_then_it_is_found_once() {
        let text = paragraph("<w:vanish/>", "Secret");
        let report = check(Document::new(&format!(
            "<w:p><w:r><mc:AlternateContent>\
             <mc:Choice Requires='wps'><wps:txbx><w:txbxContent>{text}</w:txbxContent></wps:txbx></mc:Choice>\
             <mc:Fallback><w:pict><w:txbxContent>{text}</w:txbxContent></w:pict></mc:Fallback>\
             </mc:AlternateContent><w:t>Around</w:t></w:r></w:p>"
        )));

        assert_eq!(hidden(&report), ["Secret"]);
    }

    #[test]
    fn when_a_text_box_is_above_it_then_only_paragraphs_of_the_text_count() {
        let report = check(Document::new(&format!(
            "<w:p><w:r><w:pict><w:txbxContent>{}{}</w:txbxContent></w:pict></w:r></w:p>{}",
            paragraph("", "In the box"),
            paragraph("<w:vanish/>", "Hidden in the box"),
            paragraph("<w:vanish/>", "Hidden in the text"),
        )));

        let numbers: Vec<u32> = report
            .findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::HiddenText {
                    place: Place::Paragraph { number, .. },
                    ..
                } => Some(*number),
                _ => None,
            })
            .collect();
        assert_eq!(numbers, [1, 2]);
    }

    #[test]
    fn when_it_is_shown_again_then_nothing_is_found() {
        let report = check(
            Document::new(&format!(
                "{}{}{}",
                paragraph("<w:rStyle w:val='Secret'/><w:vanish w:val='0'/>", "Shown"),
                // Only the end of the line and of the screen version are hidden
                "<w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr><w:r><w:t>Shown</w:t></w:r></w:p>",
                paragraph("<w:webHidden/>", "Shown"),
            ))
            .styles("<w:style w:type='character' w:styleId='Secret'><w:rPr><w:vanish/></w:rPr></w:style>"),
        );

        assert_eq!(report.findings, []);
    }

    #[test]
    fn when_styles_are_based_on_each_other_then_the_check_still_ends() {
        let report = check(
            Document::new(&paragraph("<w:rStyle w:val='A'/>", "Shown")).styles(
                "<w:style w:styleId='A'><w:basedOn w:val='B'/></w:style>\
                 <w:style w:styleId='B'><w:basedOn w:val='A'/></w:style>",
            ),
        );

        assert_eq!(report.findings, []);
    }
}

/// Documents with comments.
mod given_comments {
    use super::*;

    #[test]
    fn when_they_are_checked_then_text_author_and_paragraph_are_found() {
        let report = check(
            Document::new(
                "<w:p/><w:p><w:r><w:t>The price</w:t></w:r><w:r><w:commentReference w:id='7'/></w:r></w:p>",
            )
            .comments(
                "<w:comment w:id='7' w:author='Erika Muster'><w:p><w:r><w:t>Too</w:t></w:r></w:p>\
                 <w:p><w:r><w:t>high?</w:t></w:r></w:p></w:comment>\
                 <w:comment w:id='8' w:author='A'><w:p/></w:comment>",
            ),
        );

        assert_eq!(
            report.findings,
            [Finding::Comment {
                text: "Too\nhigh?".to_owned(),
                author: Some("Erika Muster".to_owned()),
                severity: Severity::Medium,
                place: Place::Paragraph {
                    part: TextPart::Body,
                    number: 2,
                    heading: None,
                    excerpt: Some("The price".to_owned()),
                },
            }]
        );
    }
}

/// Documents with properties.
mod given_properties {
    use super::*;

    #[test]
    fn when_they_are_checked_then_those_that_tell_something_are_found() {
        let report = check(
            Document::new("")
                .core(
                    "<dc:creator>Erika Muster</dc:creator><cp:lastModifiedBy>Max Muster</cp:lastModifiedBy>\
                     <dc:title></dc:title><cp:revision>4</cp:revision>\
                     <dcterms:created>2026-12-27T10:03:00Z</dcterms:created>",
                )
                .app("<Template>Normal.dotm</Template><TotalTime>95</TotalTime><Pages>2</Pages><Company>Muster GmbH</Company>")
                .custom("<property name='Project'><vt:lpwstr>Bluebird</vt:lpwstr></property>"),
        );

        let found: Vec<(PropertyName, String)> = report
            .findings
            .into_iter()
            .filter_map(|finding| match finding {
                Finding::Property { name, value, .. } => Some((name, value)),
                _ => None,
            })
            .collect();
        let expected = [
            (PropertyName::Author, "Erika Muster"),
            (PropertyName::LastEditor, "Max Muster"),
            (PropertyName::Company, "Muster GmbH"),
            (PropertyName::EditingMinutes, "95"),
            (PropertyName::Created, "2026-12-27 10:03 +00:00"),
            (PropertyName::Custom("Project".to_owned()), "Bluebird"),
        ];
        assert_eq!(
            found,
            expected.map(|(name, value)| (name, value.to_owned()))
        );
    }
}

/// A document without anything besides its text.
mod given_a_plain_document {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_all_checks_are_named() {
        let report = check(
            Document::new(&paragraph("", "Offer"))
                .footnotes("<w:footnote w:type='separator'><w:p/></w:footnote>"),
        );

        assert_eq!(report.file_kind, FileKind::Word);
        assert_eq!(report.page_count, None);
        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, []);
        assert_eq!(
            report.checked,
            [
                CheckId::TrackedChanges,
                CheckId::HiddenText,
                CheckId::Comments,
                CheckId::Properties,
                CheckId::EmbeddedFiles
            ]
        );
    }

    #[test]
    fn when_it_holds_other_files_then_the_report_says_that_nobody_looked_at_them() {
        let report = check(
            Document::new("")
                .file("word/media/image1.png")
                .file("word/embeddings/table.xlsx"),
        );

        assert_eq!(report.not_checked, [Gap::TextInImages, Gap::EmbeddedFiles]);
    }
}

/// Files that can't be read, or only in part.
mod given_a_damaged_document {
    use super::*;

    #[test]
    fn when_its_end_is_missing_then_it_is_damaged() {
        let mut content = Document::new(CHANGES).build();
        content.truncate(content.len() / 2);

        assert!(matches!(check_bytes(content), Err(CheckError::Damaged(_))));
    }

    #[test]
    fn when_its_text_is_cut_off_then_it_is_damaged() {
        let result = check_bytes(Document::new("</w:body><w:p>").build());

        assert!(matches!(result, Err(CheckError::Damaged(_))));
    }

    #[test]
    fn when_it_is_another_zip_file_then_it_is_not_supported() {
        // An empty list of parts is enough for this
        let mut content = b"PK\x03\x04".to_vec();
        content.extend_from_slice(b"PK\x05\x06");
        content.extend_from_slice(&[0; 18]);

        let result = check_bytes(content);

        assert!(
            matches!(result, Err(CheckError::Unsupported)),
            "got {result:?}"
        );
    }

    #[test]
    fn when_it_has_a_password_then_it_is_encrypted_and_an_old_one_is_not_supported() {
        let old = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1 invented".to_vec();
        let mut encrypted = old.clone();
        encrypted.extend("EncryptedPackage".encode_utf16().flat_map(u16::to_le_bytes));

        assert!(matches!(check_bytes(old), Err(CheckError::Unsupported)));
        assert!(matches!(
            check_bytes(encrypted),
            Err(CheckError::Encrypted(_))
        ));
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20)
        ) {
            let mut content = Document::new(CHANGES).core("<dc:creator>Erika Muster</dc:creator>").build();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }

        #[test]
        fn when_its_xml_is_nonsense_then_the_check_ends(xml in "(<w:(p|r|t|del|ins|vanish)/?>|</w:(p|r|t|del|ins)>|a|&#65;){0,30}") {
            drop(check_bytes(Document::new(&xml).build()));
        }
    }
}
