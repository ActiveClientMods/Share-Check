//! Tests which secrets are found in logs, other texts and recorded web requests.

use std::fmt::Write;

use checks::{
    CheckError, CheckId, FileKind, Finding, Gap, Options, Place, Report, RequestPart, SecretKind,
    Severity, check_bytes, check_file,
};
use proptest::prelude::*;
use tempfile::tempdir;
use test_files::text::{harmless_log, recording, token};

/// Checks a text.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(content: impl Into<Vec<u8>>) -> Report {
    check_bytes(content.into()).expect("the text is valid")
}

/// Returns the kind, the name and the value of each secret in the report, with its severity.
fn secrets(report: &Report) -> Vec<(SecretKind, Option<&str>, &str, Severity)> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::Secret {
                secret,
                name,
                number,
                severity,
                ..
            } => Some((
                *secret,
                name.as_deref(),
                report.secrets.get(*number)?,
                *severity,
            )),
            _ => None,
        })
        .collect()
}

/// Returns the places of the first finding and how often it is there.
#[expect(clippy::panic, reason = "a test may stop here")]
fn places(report: &Report) -> (Vec<&Place>, u32) {
    let Some(Finding::Secret {
        place,
        further_places,
        count,
        ..
    }) = report.findings.first()
    else {
        panic!("there is no secret");
    };
    (
        std::iter::once(place).chain(further_places).collect(),
        *count,
    )
}

/// Texts with one secret each.
mod given_a_log_with_a_secret {
    use SecretKind::{Authorization, Cookie, Password, Token};
    use Severity::{High, Low, Medium};

    use super::*;

    /// Checks that `text` has exactly this secret.
    fn assert_secret(
        text: &str,
        kind: SecretKind,
        name: Option<&str>,
        value: &str,
        severity: Severity,
    ) {
        assert_eq!(
            secrets(&check(text)),
            [(kind, name, value, severity)],
            "{text}"
        );
    }

    #[test]
    fn when_a_password_has_its_name_in_front_then_it_is_found() {
        for (text, name, value, severity) in [
            ("login password=hunter2 ok", "password", "hunter2", High),
            (
                "db.admin_password: 'Sommer; 2026'",
                "db.admin_password",
                "Sommer; 2026",
                High,
            ),
            (
                r#"{"user":"erika","passwd":"a,b&c1"}"#,
                "passwd",
                "a,b&c1",
                High,
            ),
            (
                r#"body: "{\"pwd\":\"gr\u00fcn7\"}""#,
                "pwd",
                r"gr\u00fcn7",
                High,
            ),
            (
                "user=erika&password=ab%21c1&next=/",
                "password",
                "ab%21c1",
                High,
            ),
            (
                "Kennwort: Winter2026! für erika",
                "Kennwort",
                "Winter2026!",
                High,
            ),
            ("password=sunflower", "password", "sunflower", Medium),
            (
                "\x1b[3mpassword\x1b[0m\x1b[2m=\x1b[0mhunter2\x1b[0m",
                "password",
                "hunter2",
                High,
            ),
        ] {
            assert_secret(text, Password, Some(name), value, severity);
        }
    }

    #[test]
    fn when_an_address_has_a_password_then_it_is_found() {
        assert_secret(
            "connecting to postgres://erika:geheim77@db.example:5432/shop",
            Password,
            Some("erika"),
            "geheim77",
            High,
        );
    }

    #[test]
    fn when_a_token_is_in_a_known_format_then_it_is_found_without_a_name() {
        for (start, length, name, severity) in [
            ("ghp_", 36, "GitHub", High),
            ("glpat-", 20, "GitLab", High),
            ("xoxb-", 40, "Slack", High),
            ("sk_live_", 24, "Stripe", High),
            ("npm_", 36, "npm", High),
        ] {
            let token = token(start, length);
            assert_secret(
                &format!("pushed with {token}."),
                Token,
                Some(name),
                &token,
                severity,
            );
        }
        let key = token("AKIA", 16).to_uppercase();
        assert_secret(
            &format!("using {key} now"),
            Token,
            Some("AWS"),
            &key,
            Medium,
        );
        let jwt = format!(
            "{}.{}.{}",
            token("eyJ", 20),
            token("eyJ", 40),
            token("", 43)
        );
        assert_secret(&format!("got {jwt}"), Token, Some("JWT"), &jwt, High);
    }

    #[test]
    fn when_a_program_colored_the_log_then_the_place_is_still_right() {
        let token = token("ghp_", 36);

        let report = check(format!(
            "\u{1b}[1;32mü{token}\u{1b}[0m \u{1b}[32m{token}\u{1b}[0m"
        ));

        assert_eq!(secrets(&report)[0].2, token);
        assert_eq!(
            places(&report).0.last(),
            Some(&&Place::Line {
                line: 1,
                column: 59
            })
        );
    }

    #[test]
    fn when_a_token_has_its_name_in_front_then_long_ones_matter_more() {
        let long = token("", 32);
        assert_secret(
            "session_id=a1b2c3d4e5f6",
            Token,
            Some("session_id"),
            "a1b2c3d4e5f6",
            Medium,
        );
        assert_secret(
            &format!("x-api-key: {long}"),
            Token,
            Some("x-api-key"),
            &long,
            High,
        );
        assert_secret(
            &format!(r#""client_secret" => "{long}""#),
            Token,
            Some("client_secret"),
            &long,
            High,
        );
        assert_secret(
            "token=a1b2c3d4e5",
            Token,
            Some("token"),
            "a1b2c3d4e5",
            Medium,
        );
        assert_secret(
            &format!("csrf_token={long}"),
            Token,
            Some("csrf_token"),
            &long,
            Medium,
        );
        assert_secret(
            &format!("GET /f?sv=2&sig={long}%3D"),
            Token,
            None,
            &format!("{long}%3D"),
            High,
        );
    }

    #[test]
    fn when_it_has_a_header_with_authorization_then_only_the_secret_part_is_taken() {
        let value = token("", 24);
        for text in [
            format!("> Authorization: Bearer {value}\r\n> Accept: */*"),
            format!(r#"curl -H "Authorization: Bearer {value}" https://shop.example"#),
            format!(r#"{{"authorization":["Bearer {value}"]}}"#),
            format!(r#"["Authorization","Bearer {value}"]"#),
        ] {
            assert_secret(&text, Authorization, Some("Bearer"), &value, High);
        }
        assert_secret(
            "Authorization: Basic ZXJpa2E6aW52",
            Authorization,
            Some("Basic"),
            "ZXJpa2E6aW52",
            High,
        );
        assert_secret(
            &format!("Proxy-Authorization: {value}"),
            Authorization,
            None,
            &value,
            High,
        );
    }

    #[test]
    fn when_it_has_cookies_then_each_is_found_and_those_of_a_session_matter_most() {
        let session = token("", 24);
        let report = check(format!(
            "Cookie: lang=de; JSESSIONID={session}; visitor={session}x\n"
        ));

        assert_eq!(
            secrets(&report),
            [
                (Cookie, Some("JSESSIONID"), session.as_str(), High),
                (
                    Cookie,
                    Some("visitor"),
                    format!("{session}x").as_str(),
                    Medium
                ),
                (Cookie, Some("lang"), "de", Low),
            ]
        );
        assert_secret(
            &format!("set-cookie: sid={session}; Path=/; Max-Age=3600; HttpOnly"),
            Cookie,
            Some("sid"),
            &session,
            High,
        );
        assert_secret(
            &format!(r#"curl -H 'Cookie: sid={session}' -o a=b"#),
            Cookie,
            Some("sid"),
            &session,
            High,
        );
    }

    #[test]
    fn when_it_has_a_private_key_then_all_its_lines_are_one_secret() {
        let kind = ["RSA PRIVATE", "KEY"].join(" ");
        let line = token("", 64);
        let key = format!("-----BEGIN {kind}-----\n{line}\n{line}\n-----END {kind}-----");

        let report = check(format!("key:\n{key}\nend"));

        assert_eq!(
            secrets(&report),
            [(SecretKind::PrivateKey, None, key.as_str(), High)]
        );
        assert_eq!(places(&report).0, [&Place::Line { line: 2, column: 1 }]);
    }
}

/// The parts of a report that leave the worker.
mod given_a_report_with_a_secret {
    use super::*;

    #[test]
    fn when_it_is_sent_or_printed_then_the_secret_isnt_in_it() {
        let secret = token("ghp_", 36);
        let report = check(format!("password=hunter2 {secret}"));

        for text in [
            serde_json::to_string(&report).unwrap(),
            format!("{report:?}"),
        ] {
            assert!(
                !text.contains("hunter2") && !text.contains(&secret),
                "{text}"
            );
            assert!(text.contains("ghp_•"), "{text}");
        }
    }
}

/// Logs that write about secrets without having one.
mod given_a_log_without_a_secret {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_it_says_what_was_checked() {
        let report = check(harmless_log());

        assert_eq!(secrets(&report), []);
        assert_eq!(report.file_kind, FileKind::Text);
        assert_eq!(report.checked, [CheckId::Secrets]);
        assert_eq!(report.not_checked, [Gap::PersonalData, Gap::ContactData]);
    }
}

/// Program code, which names secrets everywhere.
mod given_program_code_without_a_secret {
    use super::*;

    #[test]
    fn when_it_is_checked_then_types_and_names_arent_taken_for_secrets() {
        for text in [
            "fn open(password: windows_sys::core::PWSTR, token: *mut c_void)",
            "pub const ERROR_PASSWORD: WIN32_ERROR = 5;",
            "password: Option<&str>, passphrase: CString,",
            "let token = node.or2_token; self.secret: _bindgen_ty_3;",
            "InheritPrivateKey: X509RequestInheritOptions",
            "authorization: WINBIO_PRESENCE_0",
            "password=user.password password = req.body.pw",
            "size_password: u32, count: usize; passwd: self) o={rawPassword:t}}",
            "document.cookie = `lang=; path=/; max-age=34560000; samesite=lax`",
        ] {
            assert_eq!(secrets(&check(text)), [], "{text}");
        }
    }
}

/// A secret at several places.
mod given_a_secret_that_is_there_often {
    use super::*;

    #[test]
    fn when_it_is_checked_then_it_is_one_finding_with_its_places() {
        let secret = token("ghp_", 36);

        let report = check(format!("ü {secret}\r\nnothing\r\nand {secret}\n"));

        assert_eq!(report.findings.len(), 1);
        let (places, count) = places(&report);
        assert_eq!(
            places,
            [
                &Place::Line { line: 1, column: 3 },
                &Place::Line { line: 3, column: 5 }
            ]
        );
        assert_eq!(count, 2);
    }

    #[test]
    fn when_there_are_very_many_places_then_the_first_are_kept_and_all_are_counted() {
        let report = check("password=hunter2\n".repeat(50_000));

        let (places, count) = places(&report);
        assert_eq!(places.len(), 20);
        assert_eq!(count, 50_000);
    }
}

/// A log that is much larger than what is searched at once.
mod given_a_large_log {
    use super::*;

    #[test]
    fn when_secrets_are_anywhere_then_each_is_found_once_in_the_right_line() {
        let mut log = String::new();
        // The lines have different lengths, so secrets lie at all places of a block and across its end
        for number in 1..=60_000 {
            let dots = ".".repeat(number % 97);
            if number % 100 == 0 {
                writeln!(log, "{dots} password=Pw{number}!").unwrap();
            } else {
                writeln!(log, "{dots} request {number} is done").unwrap();
            }
        }

        let report = check(log);

        assert_eq!(report.findings.len(), 600);
        for finding in &report.findings {
            let Finding::Secret {
                number,
                place: Place::Line { line, column },
                count: 1,
                ..
            } = finding
            else {
                panic!("got {finding:?}");
            };
            assert_eq!(
                report.secrets.get(*number),
                Some(format!("Pw{line}!").as_str())
            );
            assert_eq!(*column, line % 97 + 11);
        }
    }

    #[test]
    fn when_all_of_it_is_one_line_then_each_secret_is_found_once() {
        let log: String = (0..30_000).fold(String::new(), |mut log, number| {
            if number % 50 == 0 {
                write!(log, r#"{{"password":"Pw{number}!"}},"#).unwrap();
            } else {
                write!(
                    log,
                    r#"{{"request":{number},"text":"{}"}},"#,
                    "ü".repeat(40)
                )
                .unwrap();
            }
            log
        });

        let report = check(log.clone());

        assert_eq!(report.findings.len(), 600);
        let letters: Vec<char> = log.chars().collect();
        for finding in &report.findings {
            let Finding::Secret {
                place: Place::Line { line: 1, column },
                count: 1,
                ..
            } = finding
            else {
                panic!("got {finding:?}");
            };
            let start = *column as usize - 1;
            assert_eq!(letters[start..start + 2], ['P', 'w']);
        }
    }

    #[test]
    fn when_it_has_too_many_secrets_then_the_most_important_stay_and_it_says_so() {
        let mut log = String::new();
        for number in 0..1500 {
            writeln!(
                log,
                "password=word\npassword=Pw{number}!\ntoken=a1b2c3{number}"
            )
            .unwrap();
        }

        let report = check(log);

        assert_eq!(report.findings.len(), 1000);
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.severity() == Severity::High)
        );
        assert!(report.not_checked.contains(&Gap::FurtherFindings));
    }
}

/// Logs in the encodings of Windows.
mod given_a_log_in_another_encoding {
    use super::*;

    #[test]
    fn when_it_is_checked_then_its_secrets_are_found() {
        let text = "\u{FEFF}Benutzer: Jörg\r\npassword=grün7";
        let wide: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let report = check(wide);
        assert_eq!(secrets(&report)[0].2, "grün7");
        assert_eq!(
            places(&report).0,
            [&Place::Line {
                line: 2,
                column: 10
            }]
        );

        // An older encoding of Windows, in which ö is one byte
        let report = check(&b"Benutzer: J\xF6rg\npassword=hunter2"[..]);
        assert_eq!(secrets(&report)[0].2, "hunter2");
    }
}

/// Recorded web requests.
mod given_recorded_web_requests {
    use super::*;

    /// Returns the method, the address and the part of the first place of each secret.
    fn request_places(report: &Report) -> Vec<(&str, u32, &str, &str, RequestPart)> {
        report
            .findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::Secret {
                    number: secret,
                    place:
                        Place::Request {
                            number,
                            method,
                            address,
                            part,
                        },
                    ..
                } => Some((
                    report.secrets.get(*secret)?,
                    *number,
                    method.as_str(),
                    address.as_str(),
                    *part,
                )),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn when_every_part_has_a_secret_then_each_is_found_in_its_part() {
        let first = r#"{"request":{"method":"GET","url":"https://shop.example/?api_key=q1w2e3r4t5z6u7i8o9p0a","headers":[
            {"name":":path","value":"/?api_key=q1w2e3r4t5z6u7i8o9p0a"},{"name":"authorization","value":"Basic ZXJpa2E6aW52"},
            {"name":"Cookie","value":"note=\"a b\"; session=s1e2s3s4i5o6n7"}]},"response":{"headers":[
            {"name":"set-cookie","value":"sid=a1a2a3a4a5\nlogin=b1b2b3b4b5; Path=/"}],"content":null}}"#;
        let second = r#"{"_webSocketMessages":[{"type":"send","data":"{\"password\":\"socket1\"}"}],
            "request":{"method":"POST","url":"https://shop.example/login","postData":{"mimeType":"application/x-www-form-urlencoded","text":"user=erika&password=hunter2"}},
            "response":{"content":{"mimeType":"application/json","text":"{\"access_token\":\"t1t2t3t4t5t6t7t8t9t0t\"}"}}}"#;

        let report = check(recording(&[first, second]));

        assert_eq!(report.file_kind, FileKind::WebRequests);
        let mut found = request_places(&report);
        found.sort_unstable_by_key(|place| (place.1, place.0));
        let shop = "shop.example/";
        let login = "shop.example/login";
        assert_eq!(
            found,
            [
                ("\"a", 1, "GET", shop, RequestPart::RequestHeaders),
                ("ZXJpa2E6aW52", 1, "GET", shop, RequestPart::RequestHeaders),
                ("a1a2a3a4a5", 1, "GET", shop, RequestPart::ResponseHeaders),
                ("b1b2b3b4b5", 1, "GET", shop, RequestPart::ResponseHeaders),
                (
                    "q1w2e3r4t5z6u7i8o9p0a",
                    1,
                    "GET",
                    shop,
                    RequestPart::Address
                ),
                (
                    "s1e2s3s4i5o6n7",
                    1,
                    "GET",
                    shop,
                    RequestPart::RequestHeaders
                ),
                ("hunter2", 2, "POST", login, RequestPart::RequestBody),
                ("socket1", 2, "POST", login, RequestPart::Messages),
                (
                    "t1t2t3t4t5t6t7t8t9t0t",
                    2,
                    "POST",
                    login,
                    RequestPart::ResponseBody
                ),
            ]
        );
    }

    #[test]
    fn when_headers_or_contents_were_left_out_then_the_lists_are_checked() {
        let entry = r#"{"request":{"url":"https://shop.example/","headers":[],"cookies":[{"name":"sid","value":"a1a2a3a4a5"}],
            "postData":{"params":[{"name":"password","value":"hunter2"}]}},"response":{"cookies":[{"name":"sid","value":"b1b2b3b4b5"}]}}"#;

        let report = check(recording(&[entry]));

        let mut found: Vec<&str> = secrets(&report).iter().map(|secret| secret.2).collect();
        found.sort_unstable();
        assert_eq!(found, ["a1a2a3a4a5", "b1b2b3b4b5", "hunter2"]);
    }

    #[test]
    fn when_a_program_or_page_names_passwords_then_only_known_tokens_are_found() {
        let token = token("ghp_", 36);
        let entry = format!(
            r#"{{"response":{{"content":{{"mimeType":"text/javascript; charset=utf-8","text":"password='x1y2z3';t='{token}'"}}}}}}"#
        );

        let report = check(recording(&[&entry]));

        assert_eq!(secrets(&report).len(), 1);
        assert_eq!(secrets(&report)[0].2, token);
    }

    #[test]
    fn when_a_content_is_in_base64_then_it_says_so_unless_it_is_an_image() {
        let content = |mime_type: &str| {
            format!(
                r#"{{"response":{{"content":{{"mimeType":"{mime_type}","encoding":"base64","text":"cGFzc3dvcmQ="}}}}}}"#
            )
        };

        let with_data = check(recording(&[
            &content("application/octet-stream"),
            &content("text/plain"),
        ]));
        let with_image = check(recording(&[&content("image/png"), &content("font/woff2")]));

        assert_eq!(
            with_data.not_checked,
            [Gap::EncodedContent, Gap::PersonalData, Gap::ContactData]
        );
        assert_eq!(
            with_image.not_checked,
            [Gap::PersonalData, Gap::ContactData]
        );
    }

    #[test]
    fn when_nothing_in_them_is_secret_then_nothing_is_found() {
        let entry = r#"{"request":{"method":"GET","url":"https://shop.example/items?page=2","headers":[
            {"name":"Accept","value":"*/*"},{"name":"User-Agent","value":"Invented/5.0 (Windows NT 10.0; Win64; x64)"},
            {"name":"If-None-Match","value":"\"5f1d7a-19c3\""}],"cookies":[]},"response":{"headers":[
            {"name":"etag","value":"\"5f1d7a-19c3\""},{"name":"content-security-policy","value":"script-src 'nonce-a1b2c3d4e5'"}],
            "content":{"mimeType":"application/json","text":"{\"items\":[{\"id\":\"a1b2c3d4e5f6\"}],\"nextPageToken\":\"a1b2c3d4e5f6\"}"}}}"#;

        assert_eq!(secrets(&check(recording(&[entry]))), []);
    }

    #[test]
    fn when_they_are_cut_off_or_wrong_then_they_are_damaged() {
        let whole = recording(&[r#"{"request":{"url":"https://shop.example/?password=hunter2"}}"#]);
        for content in [
            whole[..whole.len() - 4].to_vec(),
            whole[..60].to_vec(),
            br#"{"log":{"version":"1.2"}}"#.to_vec(),
            br#"{"log":{"entries":{}}}"#.to_vec(),
        ] {
            assert!(matches!(check_bytes(content), Err(CheckError::Damaged(_))));
        }
    }
}

/// Logs in JSON that start nearly like recorded web requests.
mod given_a_log_in_json {
    use super::*;

    #[test]
    fn when_it_is_checked_then_it_is_a_text() {
        let report =
            check("{\"log\":{\"level\":\"info\"},\"password\":\"hunter2\"}\n{\"log\":\"next\"}\n");

        assert_eq!(report.file_kind, FileKind::Text);
        assert_eq!(secrets(&report).len(), 1);
    }
}

/// A log on the disk.
mod given_a_log_on_the_disk {
    use super::*;

    #[test]
    fn when_it_is_checked_then_all_of_it_is_read() {
        let folder = tempdir().unwrap();
        let path = folder.path().join("server.log");
        std::fs::write(&path, "x\n".repeat(10_000) + "password=hunter2").unwrap();

        let report = check_file(&path, Options::default()).unwrap();

        assert_eq!(
            places(&report).0,
            [&Place::Line {
                line: 10_001,
                column: 10
            }]
        );
    }
}

proptest! {
    /// Texts of any kind never stop the check.
    #[test]
    fn given_any_text_when_it_is_checked_then_it_doesnt_panic(
        text in "(password|token|Cookie|Authorization|Bearer|://|:|=|\"|'|;|@| |\n|ü|a1|\\\\|\\PC){0,60}"
    ) {
        let _ = check_bytes(text.into_bytes());
    }

    /// Damaged recordings never stop the check.
    #[test]
    fn given_a_damaged_recording_when_it_is_checked_then_it_doesnt_panic(
        position in 0_usize..200, byte in any::<u8>()
    ) {
        let mut content = recording(&[r#"{"request":{"url":"https://shop.example/","headers":[{"name":"a","value":"b"}]}}"#]);
        let position = position % content.len();
        content[position] = byte;
        let _ = check_bytes(content);
    }
}
