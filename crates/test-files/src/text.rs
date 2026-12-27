//! Builds logs and recorded web requests.

/// The letters of invented tokens.
const LETTERS: &[u8] = b"a7Kd2Rm9XwQ4tZ6bVn8Hs3Lp5Yc1Jf0Ge";

/// Returns an invented token with this start and `length` further letters.
///
/// It is put together here, as services that scan public code would take a whole one for a real one.
#[must_use]
pub fn token(start: &str, length: usize) -> String {
    let letters = LETTERS.iter().cycle().take(length).copied().map(char::from);
    start.chars().chain(letters).collect()
}

/// Returns a recording of web requests, in the format HAR, with these entries.
#[must_use]
pub fn recording(entries: &[&str]) -> Vec<u8> {
    format!(
        r#"{{ "log": {{ "version": "1.2", "creator": {{ "name": "Invented", "version": "1" }}, "pages": [], "entries": [{}] }} }}"#,
        entries.join(",\n")
    )
    .into_bytes()
}

/// Returns a log of a server in which nothing is secret, although it writes about secrets.
#[must_use]
pub fn harmless_log() -> String {
    "2026-12-27 10:03:00 INFO  Started in 312 ms, pid=4711, port: 8080\n\
     2026-12-27 10:03:01 WARN  Invalid password: attempt 3 of 5 for user erika\n\
     2026-12-27 10:03:01 DEBUG Authorization: required, scheme: Bearer or Basic\n\
     2026-12-27 10:03:02 DEBUG password=*** token=[REDACTED] secret=null api_key=${API_KEY}\n\
     2026-12-27 10:03:02 DEBUG Authorization: Bearer <token> Cookie: ***\n\
     2026-12-27 10:03:03 ERROR SyntaxError: Unexpected token: } at line 12, column 5\n\
     2026-12-27 10:03:04 INFO  max_tokens=4096 token_count: 1234 nextPageToken=\"CAUQAA3xYz9812\"\n\
     2026-12-27 10:03:05 INFO  commit 9f3c1d2e4b5a69788796a5b4c3d2e1f00f1e2d3c, request_id=7f3e2a10-1111-4222-8333-944455556666\n\
     2026-12-27 10:03:06 INFO  PWD=/home/runner/work/app OLDPWD=C:\\build pwd: C:\\work\n\
     2026-12-27 10:03:07 INFO  Password: changed\n\
     2026-12-27 10:03:08 INFO  {\"password\":\"Enter your password\",\"token\":\"string\",\"cookie\":true}\n\
     2026-12-27 10:03:09 INFO  password = config.database.password; token = getToken(user)\n\
     2026-12-27 10:03:10 INFO  Cookies: enabled, cookie: none, set-cookie: missing\n\
     2026-12-27 10:03:11 INFO  GET https://shop.example:8443/items?page=2&sort=name@asc 200\n\
     2026-12-27 10:03:12 INFO  Session ID: 4d1707ae-820f-1645-8485-5a820b2a40da\n"
        .to_owned()
}
