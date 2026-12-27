//! Tells real secrets from words that only stand in their place.

/// The fewest letters of something that was made by chance.
const SHORTEST_RANDOM: usize = 8;

/// Words that stand where a secret could be, in programs, logs and forms.
const WORDS: &[&str] = &[
    "accepted",
    "bool",
    "boolean",
    "changed",
    "confirmed",
    "correct",
    "default",
    "deleted",
    "denied",
    "disabled",
    "empty",
    "enabled",
    "error",
    "expired",
    "failed",
    "false",
    "filtered",
    "found",
    "hidden",
    "incorrect",
    "invalid",
    "masked",
    "mismatch",
    "missing",
    "needed",
    "nil",
    "no",
    "none",
    "not",
    "null",
    "number",
    "object",
    "ok",
    "optional",
    "provided",
    "redacted",
    "refreshed",
    "rejected",
    "removed",
    "required",
    "reset",
    "revoked",
    "saved",
    "secret",
    "set",
    "str",
    "string",
    "success",
    "text",
    "token",
    "true",
    "undefined",
    "unknown",
    "unset",
    "updated",
    "valid",
    "value",
    "varchar",
    "unsafe",
    "self",
    "pass",
    "new",
    "typeof",
    "usize",
    "isize",
    "option",
    "wrong",
    "yes",
    "abgelaufen",
    "falsch",
    "fehlt",
    "geheim",
    "geändert",
    "leer",
    "ungültig",
    "unbekannt",
    "erforderlich",
];

/// Returns whether a value only stands for a secret, as `null`, `***` or `${PASSWORD}` do.
pub fn is_placeholder(value: &str) -> bool {
    let value = value.trim();
    let first = value.chars().next();
    let is_repeated = value.chars().all(|letter| Some(letter) == first);
    let is_masked = ["***", "•••", "...", "…", "xxxx", "XXXX", "EXAMPLE"]
        .iter()
        .any(|part| value.contains(part));
    let is_variable = match value.strip_prefix('$') {
        Some(name) => !name.starts_with(|letter: char| letter.is_ascii_digit()),
        None => {
            value.starts_with(['{', '%', '<']) || (value.starts_with('[') && value.ends_with(']'))
        }
    };
    let word = value
        .trim_matches(|letter: char| letter.is_ascii_punctuation())
        .to_lowercase();
    is_repeated || is_masked || is_variable || WORDS.contains(&word.as_str())
}

/// Returns whether a value has only letters, as words have.
pub fn is_word(value: &str) -> bool {
    value.chars().all(char::is_alphabetic)
}

/// Returns whether a value is something that a program works out, such as `user.name` or `read()`.
pub fn is_program_code(value: &str) -> bool {
    let is_name = |part: &str| {
        part.starts_with(|letter: char| letter.is_ascii_alphabetic() || letter == '_')
            && part
                .bytes()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == b'_')
    };
    // Tokens can have dots too, but they have digits and rarely such lines
    let is_member = value.contains('.')
        && value.split('.').all(is_name)
        && (value.contains('_') || !value.bytes().any(|letter| letter.is_ascii_digit()));
    let is_pointer = ["*mut", "*const"].contains(&value);
    let is_number_type = value
        .strip_prefix(['i', 'u', 'f'])
        .is_some_and(|bits| ["8", "16", "32", "64", "128"].contains(&bits));
    is_member
        || is_pointer
        || is_number_type
        || value.ends_with([')', '}'])
        || value.contains('(')
        || value.contains("::")
        || value.starts_with("_")
}

/// Returns whether a value looks like the name of a type or constant in a program, such as `WIN32_ERROR` or
/// `X509Request`. Passwords can look like this too, so this only counts where programs name types.
pub fn is_type_name(value: &str) -> bool {
    let is_name = value.starts_with(|letter: char| letter.is_ascii_uppercase())
        && value
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == b'_');
    let count = |is_counted: fn(&u8) -> bool| value.bytes().filter(is_counted).count();
    let has_lowercase = count(u8::is_ascii_lowercase) > 0;
    let is_constant = !has_lowercase && (value.contains('_') || count(u8::is_ascii_digit) == 0);
    let digit_groups = value
        .split(|letter: char| !letter.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .count();
    let is_type = has_lowercase
        && count(u8::is_ascii_uppercase) > 1
        && digit_groups < 2
        && !value.ends_with(|letter: char| letter.is_ascii_digit());
    is_name && (is_constant || is_type || value.len() < 3)
}

/// Returns whether a value looks as if it was made by chance: long enough, with letters and digits, and
/// no address or path.
pub fn is_random(value: &str) -> bool {
    value.len() >= SHORTEST_RANDOM
        && value.bytes().any(|letter| letter.is_ascii_alphabetic())
        && value.bytes().any(|letter| letter.is_ascii_digit())
        && value
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || b"_-./+=~:%|".contains(&letter))
        && !value.starts_with(['/', '.'])
        && !value.contains("://")
}

/// Returns whether a value is a number for a thing, such as `550e8400-e29b-41d4-a716-446655440000`. It
/// can be secret or not.
pub fn is_uuid(value: &str) -> bool {
    let lengths = value.split('-').map(|part| {
        part.bytes()
            .all(|letter| letter.is_ascii_hexdigit())
            .then_some(part.len())
    });
    lengths.eq([8, 4, 4, 4, 12].map(Some))
}

#[cfg(test)]
mod tests {
    //! Tests what counts as a secret.

    use super::*;

    /// Values from logs and programs.
    mod given_a_value {
        use super::*;

        #[test]
        fn when_it_stands_for_a_secret_then_it_is_a_placeholder() {
            for value in [
                "null",
                "***",
                "xxxxxx",
                "${PASSWORD}",
                "$PASSWORD",
                "{{token}}",
                "%s",
                "<password>",
                "[REDACTED]",
                "Required.",
                "ab••••••",
                "----",
                "AKIAIOSFODNN7EXAMPLE",
            ] {
                assert!(is_placeholder(value), "{value}");
            }
        }

        #[test]
        fn when_it_is_a_secret_then_it_is_no_placeholder() {
            for value in [
                "hunter2",
                "$2b$10$abcdefgh",
                "Sommer!2026",
                "p[a]ss",
                "topsecret",
            ] {
                assert!(!is_placeholder(value), "{value}");
            }
        }

        #[test]
        fn when_it_was_made_by_chance_then_it_looks_random() {
            for (value, expected) in [
                ("a1b2c3d4e5", true),
                ("dGVzdA8xYz==", true),
                ("someIdentifier", false),
                ("1234567890", false),
                ("/usr/lib/x86_64", false),
                ("https://example.com/1", false),
                ("a1b2", false),
            ] {
                assert_eq!(is_random(value), expected, "{value}");
            }
        }

        #[test]
        fn when_it_is_a_uuid_then_it_is_known() {
            assert!(is_uuid("550e8400-e29b-41d4-a716-446655440000"));
            assert!(!is_uuid("550e8400-e29b-41d4-a716"));
            assert!(!is_uuid("550e8400-e29b-41d4-a716-44665544000z"));
        }
    }
}
