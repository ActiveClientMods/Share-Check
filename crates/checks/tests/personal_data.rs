//! Tests the search for email addresses, phone numbers and account numbers in logs.

use checks::{
    CheckId, FileKind, Finding, Gap, Options, PersonalDataKind, Place, Report, Severity,
    check_bytes, check_bytes_for,
};
use proptest::prelude::*;

/// Checks a text and looks for data about people.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(text: &str) -> Report {
    let personal_data = true;
    check_bytes_for(text.into(), Options { personal_data }).expect("the text is valid")
}

/// Returns the kinds and texts of the data about people.
fn found(report: &Report) -> Vec<(PersonalDataKind, &str)> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::PersonalData { data, text, .. } => Some((*data, text.as_str())),
            _ => None,
        })
        .collect()
}

/// Logs with data about people.
mod given_a_log_with_personal_data {
    use super::*;

    #[test]
    fn when_the_search_is_on_then_each_value_is_one_finding_with_its_places() {
        let report = check("Login of erika@muster.example\nok\nMail to erika@muster.example sent");

        assert_eq!(
            report.findings,
            [Finding::PersonalData {
                data: PersonalDataKind::EmailAddress,
                text: "erika@muster.example".to_owned(),
                severity: Severity::Medium,
                place: Place::Line {
                    line: 1,
                    column: 10
                },
                further_places: vec![Place::Line { line: 3, column: 9 }],
                count: 2,
            }]
        );
        assert_eq!(report.checked, [CheckId::Secrets, CheckId::PersonalData]);
        assert_eq!(report.not_checked, [Gap::PersonalData]);
    }

    #[test]
    fn when_the_search_is_off_then_nothing_is_found_and_the_report_says_so() {
        let report = check_bytes(b"Login of erika@muster.example".to_vec()).unwrap();

        assert_eq!(report.findings, []);
        assert_eq!(report.checked, [CheckId::Secrets]);
        assert_eq!(report.not_checked, [Gap::PersonalData, Gap::ContactData]);
    }

    #[test]
    fn when_it_has_email_addresses_then_all_ways_to_write_them_are_found() {
        for (text, address) in [
            (
                "to=<erika.muster+shop@mail.muster.example>,",
                "erika.muster+shop@mail.muster.example",
            ),
            (r#"{"user":"erika@muster.example"}"#, "erika@muster.example"),
            ("mailto:erika@muster.example.", "erika@muster.example"),
            (
                "GET /reset?mail=erika%40muster.example&x=1",
                "erika%40muster.example",
            ),
            (
                "GET https://shop.example/users/erika@muster.example",
                "erika@muster.example",
            ),
            (
                "jörg.müller@muster.example: unknown user",
                "jörg.müller@muster.example",
            ),
        ] {
            assert_eq!(
                found(&check(text)),
                [(PersonalDataKind::EmailAddress, address)]
            );
        }
    }

    #[test]
    fn when_it_has_phone_numbers_then_all_ways_to_write_them_are_found() {
        for (text, number) in [
            ("call +49 171 3920012 now", "+49 171 3920012"),
            ("from=+491713920012,", "+491713920012"),
            ("+49 (0)171 39 200-12", "+49 (0)171 39 200-12"),
            ("GET /sms?to=%2B491713920012", "%2B491713920012"),
            (r#""phoneNumber": "0171 3920012""#, "0171 3920012"),
            ("Telefon: 0171/3920012", "0171/3920012"),
            ("mobile_no=01713920012", "01713920012"),
        ] {
            assert_eq!(
                found(&check(text)),
                [(PersonalDataKind::PhoneNumber, number)]
            );
        }
    }

    #[test]
    fn when_it_has_account_numbers_then_those_with_right_check_digits_are_found() {
        for number in [
            "DE89370400440532013000",
            "DE89 3704 0044 0532 0130 00",
            "GB82 WEST 1234 5698 7654 32",
            "NO9386011117947",
        ] {
            let text = format!("iban {number}, EUR");

            assert_eq!(
                found(&check(&text)),
                [(PersonalDataKind::AccountNumber, number)]
            );
        }
    }

    #[test]
    fn when_it_has_a_password_too_then_the_secret_comes_first() {
        let report = check("user=erika@muster.example password=hunter2secret");

        assert_eq!(report.findings.len(), 2);
        assert!(matches!(report.findings[0], Finding::Secret { .. }));
        assert_eq!(
            found(&report),
            [(PersonalDataKind::EmailAddress, "erika@muster.example")]
        );
    }

    #[test]
    fn when_web_requests_were_recorded_then_only_their_pages_are_left_out() {
        let recording = |kind: &str| {
            format!(
                r#"{{"log":{{"version":"1.2","entries":[{{"request":{{"method":"GET","url":"https://shop.example/"}},
                "response":{{"content":{{"mimeType":"{kind}","text":"Contact erika@muster.example"}}}}}}]}}}}"#
            )
        };
        let report = check(&recording("application/json"));

        assert_eq!(report.file_kind, FileKind::WebRequests);
        assert_eq!(
            found(&report),
            [(PersonalDataKind::EmailAddress, "erika@muster.example")]
        );
        assert_eq!(found(&check(&recording("text/html"))), []);
    }
}

/// Things in logs that only look a little like data about people.
mod given_a_log_without_personal_data {
    use super::*;

    #[test]
    fn when_it_has_other_things_with_an_at_then_nothing_is_found() {
        for text in [
            "Installed react@18.2.0-next.canary and vite@8.4.6",
            "logo@2x.png icon@large.svg",
            "git@github.com:erika/shop.git",
            "Cloning ssh://deploy@server.example/shop",
            "scp a.txt deploy@server.example:/var/www",
            "<a1b2c3d4e5f6a7b8c9d0e1f2@mail.muster.example>",
            "noreply@muster.example user@example.com",
            "java.lang.Object@1b6d3586 @media @muster.example",
        ] {
            assert_eq!(found(&check(text)), [], "in {text}");
        }
    }

    #[test]
    fn when_it_has_other_numbers_then_nothing_is_found() {
        for text in [
            "27/Dec/2026:10:03:00 +0100 1234567890",
            "2026-12-27T10:03:00+01:00",
            "+12 2026-12-27 10:03:00",
            "offset+1048576000 took 12345678901 ns",
            "+1.234567890123",
            "phone=+1234567890 phone=0000000000",
            "phone: 123 mobile=true",
            "id 4915112345678",
            "x+491713920012a",
        ] {
            assert_eq!(found(&check(text)), [], "in {text}");
        }
    }

    #[test]
    fn when_it_has_numbers_like_accounts_then_nothing_is_found() {
        for text in [
            "DE88370400440532013000",
            "DE893704004405320130001",
            "XY89370400440532013000",
            "DE89370400",
            "de89370400440532013000",
        ] {
            assert_eq!(found(&check(text)), [], "in {text}");
        }
    }
}

/// Texts that nobody wrote.
mod given_any_text {
    use super::*;

    proptest! {
        #[test]
        fn when_it_is_searched_then_the_check_ends(
            text in "([A-Z]{2}[0-9]{2}|[+@%.:/ ]|[a-zü0-9]{1,4}){0,60}"
        ) {
            // Any answer is fine as long as there is one
            drop(check_bytes_for(text.into(), Options { personal_data: true }));
        }
    }
}
