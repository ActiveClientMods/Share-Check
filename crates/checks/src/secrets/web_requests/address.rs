//! Makes the address of a request ready to be shown.

use crate::secrets::value::is_random;
use crate::text::excerpt;

/// The fewest letters of a part of a path that can be a secret.
const SHORTEST_SECRET: usize = 16;

/// Returns the address without the name of a user, without what follows the path, and without parts of the
/// path that can be secret, as in links to reset a password.
pub fn shown_address(url: &str) -> String {
    let address = url.split(['?', '#']).next().unwrap_or_default();
    let (host, path) = match address.split_once("://") {
        Some((_, rest)) => rest.split_once('/').unwrap_or((rest, "")),
        // Addresses without a host hold their content themselves, as those that start with `data:`
        None => return address.split(':').next().unwrap_or_default().to_owned(),
    };
    let host = host.rsplit('@').next().unwrap_or_default();
    let path = path.split('/').map(|part| {
        if part.len() >= SHORTEST_SECRET && is_random(part) {
            "…"
        } else {
            part
        }
    });
    let path: Vec<&str> = path.collect();
    excerpt(&format!("{host}/{}", path.join("/"))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    //! Tests that an address shows no secret.

    use super::*;

    /// Addresses with and without secrets.
    mod given_an_address {
        use super::*;

        #[test]
        fn when_it_is_shown_then_only_its_harmless_parts_are_left() {
            for (url, shown) in [
                (
                    "https://shop.example/api/v2/login?token=abc#top",
                    "shop.example/api/v2/login",
                ),
                (
                    "https://erika:geheim1@shop.example:8080/",
                    "shop.example:8080/",
                ),
                (
                    "https://shop.example/reset/a1b2c3d4e5f6a7b8c9",
                    "shop.example/reset/…",
                ),
                ("data:text/plain;base64,aW52ZW50ZWQ=", "data"),
                ("", ""),
            ] {
                assert_eq!(shown_address(url), shown);
            }
        }
    }
}
