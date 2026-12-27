//! Tests which properties of a document are found.

use checks::{Finding, Gap, Place, PropertyName, Report, Severity, check_bytes};
use test_files::pdf::{Document, Page};

/// Checks a document.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(document: Document) -> Report {
    check_bytes(document.build()).expect("the document is valid")
}

/// Returns a document with one empty page.
fn document() -> Document {
    Document::new(vec![Page::new()])
}

/// Returns XMP with these properties.
fn xmp(properties: &str) -> String {
    format!(
        "<x:xmpmeta xmlns:x='adobe:ns:meta/'><rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
         <rdf:Description rdf:about='' xmlns:dc='http://purl.org/dc/elements/1.1/' \
         xmlns:xmp='http://ns.adobe.com/xap/1.0/' xmlns:pdf='http://ns.adobe.com/pdf/1.3/' \
         xmlns:pdfx='http://ns.adobe.com/pdfx/1.3/' xmlns:xmpMM='http://ns.adobe.com/xap/1.0/mm/'>\
         {properties}</rdf:Description></rdf:RDF></x:xmpmeta>"
    )
}

/// Returns the names and values of the properties that were found.
fn properties(report: &Report) -> Vec<(PropertyName, &str)> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::Property {
                name,
                value,
                place: Place::Document,
                ..
            } => Some((name.clone(), value.as_str())),
            _ => None,
        })
        .collect()
}

/// Documents with the older list of properties.
mod given_a_list_of_properties {
    use super::*;

    #[test]
    fn when_it_is_checked_then_all_are_found_with_people_and_companies_first() {
        let report = check(
            document()
                .info("Title", "Angebot für März")
                .info("Creator", "Invented Writer 7")
                .info("Producer", "Invented Writer 7")
                .info("CreationDate", "D:20261227100300+01'00'")
                .info("Project", "Secret plan")
                .info("Company", "Muster GmbH")
                .info("Author", "Erika Muster"),
        );

        assert_eq!(
            properties(&report),
            [
                (PropertyName::Author, "Erika Muster"),
                (PropertyName::Company, "Muster GmbH"),
                (PropertyName::Title, "Angebot für März"),
                (PropertyName::Program, "Invented Writer 7"),
                (PropertyName::Created, "2026-12-27 10:03 +01:00"),
                (PropertyName::Custom("Project".to_owned()), "Secret plan"),
            ]
        );
        assert_eq!(report.findings[1].severity(), Severity::Medium);
        assert_eq!(report.findings[2].severity(), Severity::Low);
    }

    #[test]
    fn when_the_values_are_empty_then_nothing_is_found() {
        let report = check(document().info("Author", "").info("Title", " "));

        assert_eq!(report.findings, []);
    }
}

/// Documents with the newer list of properties.
mod given_xmp {
    use super::*;

    #[test]
    fn when_it_is_checked_then_its_properties_are_found_and_technical_ones_are_not() {
        let report = check(document().xmp(xmp(
            "<dc:creator><rdf:Seq><rdf:li>Erika Muster</rdf:li><rdf:li>Max Muster</rdf:li></rdf:Seq></dc:creator>\
             <dc:format>application/pdf</dc:format>\
             <xmp:ModifyDate>2026-12-27T10:03:00Z</xmp:ModifyDate>\
             <pdfx:Manager>Dr. Beispiel</pdfx:Manager>\
             <xmpMM:DocumentID>uuid:0</xmpMM:DocumentID>",
        )));

        assert_eq!(
            properties(&report),
            [
                (PropertyName::Author, "Erika Muster, Max Muster"),
                (PropertyName::Manager, "Dr. Beispiel"),
                (PropertyName::Changed, "2026-12-27 10:03 +00:00"),
            ]
        );
        assert_eq!(report.not_checked, []);
    }

    #[test]
    fn when_both_lists_say_the_same_then_it_is_found_once() {
        let report = check(
            document()
                .info("Author", "Erika Muster")
                .info("CreationDate", "D:20261227100300+01'00'")
                .xmp(xmp(
                    "<dc:creator><rdf:Seq><rdf:li>Erika Muster</rdf:li></rdf:Seq></dc:creator>\
                     <xmp:CreateDate>2026-12-27T10:03:00+01:00</xmp:CreateDate>",
                )),
        );

        assert_eq!(properties(&report).len(), 2);
    }

    #[test]
    fn when_it_is_damaged_then_the_rest_is_found_and_the_report_says_so() {
        let whole = xmp("<pdf:Producer>Invented Writer</pdf:Producer><dc:title>Lost</dc:title>");
        let cut = whole.split("Lost").next().unwrap_or_default();

        let report = check(document().info("Author", "Erika Muster").xmp(cut));

        assert_eq!(
            properties(&report),
            [
                (PropertyName::Author, "Erika Muster"),
                (PropertyName::Program, "Invented Writer"),
            ]
        );
        assert_eq!(report.not_checked, [Gap::UnreadableProperties]);
    }
}

/// A document that was changed by a program that adds to the end of the file.
mod given_a_changed_document {
    use super::*;

    #[test]
    fn when_the_end_names_a_missing_list_then_the_one_before_is_used() {
        let mut content = document().info("Author", "Erika Muster").build();
        content.extend_from_slice(b"\n% /Info 999 0 R /Info x");

        let report = check_bytes(content).unwrap();

        assert_eq!(
            properties(&report),
            [(PropertyName::Author, "Erika Muster")]
        );
    }
}
