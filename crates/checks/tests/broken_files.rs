//! Tests what happens with files that can't be checked.

use checks::{CheckError, check_bytes};
use proptest::prelude::*;
use test_files::pdf::{Document, Page};

/// Returns a document with covered text and properties.
fn document() -> Vec<u8> {
    let page = Page::new()
        .text(72.0, 700.0, "Erika Muster")
        .bar([70.0, 696.0, 80.0, 14.0], 0.0)
        .image("Photo", [300.0, 300.0, 100.0, 100.0]);
    Document::new(vec![page])
        .info("Author", "Erika Muster")
        .info("CreationDate", "D:20261227100300+01'00'")
        .xmp("<r:RDF xmlns:r='http://www.w3.org/1999/02/22-rdf-syntax-ns#'><r:Description x:a='&lt;' xmlns:x='x'><x:b>c</x:b></r:Description></r:RDF>")
        .build()
}

/// Content that is no PDF document.
mod given_a_file_of_another_kind {
    use super::*;

    #[test]
    fn when_it_is_checked_then_it_is_not_supported() {
        assert!(matches!(
            check_bytes(b"just some text".to_vec()),
            Err(CheckError::Unsupported)
        ));
    }

    #[test]
    fn when_it_is_empty_then_it_is_not_supported() {
        assert!(matches!(
            check_bytes(Vec::new()),
            Err(CheckError::Unsupported)
        ));
    }
}

/// A document that needs a password.
mod given_an_encrypted_document {
    use super::*;

    #[test]
    fn when_it_is_checked_then_it_is_encrypted() {
        // The values that belong to the password are invented, so no password fits
        let value = "00".repeat(32);
        let encryption = format!(
            "trailer\n<< /Encrypt << /Filter /Standard /V 1 /R 2 /P -4 /O <{value}> /U <{value}> >> /ID [<00> <00>]"
        );
        let mut content = document();
        let start = content
            .windows(7)
            .rposition(|bytes| bytes == b"trailer")
            .unwrap();
        let rest = content.split_off(start);
        content.extend(encryption.bytes());
        content.extend(&rest[b"trailer\n<<".len()..]);

        let result = check_bytes(content);

        assert!(
            matches!(result, Err(CheckError::Encrypted(_))),
            "got {result:?}"
        );
    }
}

/// Documents with missing or changed parts.
mod given_a_damaged_document {
    use super::*;

    #[test]
    fn when_only_its_start_is_left_then_it_is_damaged() {
        let mut content = document();
        content.truncate(40);

        assert!(matches!(check_bytes(content), Err(CheckError::Damaged(_))));
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..40)
        ) {
            let mut content = document();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }

        #[test]
        fn when_its_end_is_missing_then_the_check_ends(length in any::<prop::sample::Index>()) {
            let mut content = document();
            content.truncate(length.index(content.len()));
            drop(check_bytes(content));
        }
    }
}
