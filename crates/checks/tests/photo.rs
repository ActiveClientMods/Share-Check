//! Tests what is found in photos and other images.

use checks::{
    CheckError, CheckId, FileKind, Finding, Gap, Place, PropertyName, Report, Severity, check_bytes,
};
use proptest::prelude::*;
use test_files::exif::{Tag, Value};
use test_files::heif::Heif;
use test_files::image::{Jpeg, Png, camera_data, field, location as place, text};

/// Checks an image.
#[expect(clippy::expect_used, reason = "a test may stop here")]
fn check(content: Vec<u8>) -> Report {
    check_bytes(content).expect("the image is valid")
}

/// Returns the names and values of the properties that were found.
fn properties(report: &Report) -> Vec<(PropertyName, &str)> {
    report
        .findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::Property { name, value, .. } => Some((name.clone(), value.as_str())),
            _ => None,
        })
        .collect()
}

/// Returns the place where the photo was taken.
fn location(report: &Report) -> Option<(f64, f64)> {
    report.findings.iter().find_map(|finding| match finding {
        Finding::Location {
            latitude,
            longitude,
            severity: Severity::High,
            place: Place::Document,
        } => Some((*latitude, *longitude)),
        _ => None,
    })
}

/// Returns XMP with these attributes.
fn xmp(attributes: &str) -> String {
    format!(
        "<rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'><rdf:Description \
         xmlns:exif='http://ns.adobe.com/exif/1.0/' xmlns:photoshop='http://ns.adobe.com/photoshop/1.0/' \
         {attributes}/></rdf:RDF>"
    )
}

/// Returns a text in the encoding of Windows.
fn windows_text(text: &str) -> Value {
    Value::Byte(text.encode_utf16().flat_map(u16::to_le_bytes).collect())
}

/// Photos that know where they were taken.
mod given_a_photo_with_a_place {
    use super::*;

    #[test]
    fn when_the_camera_wrote_it_then_it_is_found_and_comes_first() {
        let report = check(
            Jpeg::default()
                .field(text(Tag::Artist, "Erika Muster"))
                .location(([33, 30, 36], "S"), ([70, 15, 0], "W"))
                .build(),
        );

        assert_eq!(report.file_kind, FileKind::Image);
        assert!(matches!(report.findings[0], Finding::Location { .. }));
        assert_eq!(location(&report), Some((-33.51, -70.25)));
    }

    #[test]
    fn when_only_the_newer_list_has_it_then_it_is_found() {
        let list =
            xmp("exif:GPSLatitude='54,30.0N' exif:GPSLongitude='7,15,0E' photoshop:City='Köln'");

        let report = check(Jpeg::default().xmp(&list).build());

        assert_eq!(location(&report), Some((54.5, 7.25)));
        assert_eq!(properties(&report), [(PropertyName::PlaceName, "Köln")]);
    }

    #[test]
    fn when_the_camera_had_no_signal_then_nothing_is_found() {
        let report = check(
            Jpeg::default()
                .location(([0, 0, 0], "N"), ([0, 0, 0], "E"))
                .build(),
        );

        assert_eq!(report.findings, []);
    }
}

/// Photos with other data.
mod given_a_photo_with_camera_data {
    use super::*;

    #[test]
    fn when_it_is_checked_then_people_and_numbers_come_before_camera_and_dates() {
        let report = check(
            Jpeg::default()
                .field(text(Tag::Make, "INVENTED"))
                .field(text(Tag::Model, "Invented Phone 9"))
                .field(text(Tag::DateTimeOriginal, "2026:12:27 10:03:00"))
                .field(text(Tag::OffsetTimeOriginal, "+01:00"))
                .field(text(Tag::BodySerialNumber, "SN-000123"))
                .field(text(Tag::CameraOwnerName, "Erika Muster"))
                .field(text(Tag::LensModel, " "))
                .xmp(&xmp("exif:DateTimeOriginal='2026-12-27T10:03:00'"))
                .build(),
        );

        assert_eq!(
            properties(&report),
            [
                (PropertyName::SerialNumber, "SN-000123"),
                (PropertyName::CameraOwner, "Erika Muster"),
                (PropertyName::Camera, "Invented Phone 9"),
                (PropertyName::Taken, "2026-12-27 10:03 +01:00"),
            ]
        );
    }

    #[test]
    fn when_someone_wrote_remarks_then_all_kinds_of_them_are_found() {
        let author = Tag(test_files::exif::Context::Tiff, 0x9C9D);
        let remark = b"UNICODE\0G\0r\0\xFC\0\xDF\0e\0".to_vec();

        let report = check(
            Jpeg::default()
                .field(field(author, windows_text("Erika Müller")))
                .field(field(Tag::UserComment, Value::Undefined(remark, 0)))
                .segment(0xFE, "Für März".as_bytes())
                .build(),
        );

        assert_eq!(
            properties(&report),
            [
                (PropertyName::Author, "Erika Müller"),
                (PropertyName::Description, "Für März"),
                (PropertyName::Description, "Grüße"),
            ]
        );
    }

    #[test]
    fn when_a_program_stores_a_remark_as_plain_bytes_then_it_is_found_too() {
        let remark = Value::Byte(b"ASCII\0\0\0For the boss".to_vec());

        let report = check(
            Jpeg::default()
                .field(field(Tag::UserComment, remark))
                .build(),
        );

        assert_eq!(
            properties(&report),
            [(PropertyName::Description, "For the boss")]
        );
    }

    #[test]
    fn when_it_holds_more_than_can_be_read_then_the_report_says_so() {
        let report = check(
            Jpeg::default()
                .field(field(Tag::MakerNote, Value::Undefined(vec![1; 20], 0)))
                .segment(0xED, b"Photoshop 3.0\x008BIM\x04\x04\0\0\0\0\0\0")
                .behind(b"\0\0\0\x18ftypmp42")
                .build(),
        );

        assert_eq!(report.findings, []);
        assert_eq!(
            report.not_checked,
            [Gap::PressData, Gap::DataBehindImage, Gap::MakerNotes]
        );
    }
}

/// PNG files, which hold texts.
mod given_a_png_file {
    use super::*;

    #[test]
    fn when_it_has_texts_then_all_kinds_of_them_are_found() {
        let list = xmp("photoshop:City='Berlin'");
        let report = check(
            Png::default()
                .text("Author", "Erika Muster")
                .packed_text("parameters", "a picture of a cat")
                .chunk(b"iTXt", "Title\0\0\0de\0Titel\0Für März".as_bytes())
                .chunk(
                    b"iTXt",
                    format!("XML:com.adobe.xmp\0\0\0\0\0{list}").as_bytes(),
                )
                .chunk(
                    b"eXIf",
                    &camera_data(&[text(Tag::Software, "Invented Paint")]),
                )
                .build(),
        );

        assert_eq!(
            properties(&report),
            [
                (PropertyName::Author, "Erika Muster"),
                (PropertyName::PlaceName, "Berlin"),
                (PropertyName::Title, "Für März"),
                (PropertyName::Program, "Invented Paint"),
                (
                    PropertyName::Custom("parameters".to_owned()),
                    "a picture of a cat"
                ),
            ]
        );
        assert_eq!(report.not_checked, []);
    }

    #[test]
    fn when_a_packed_text_is_damaged_or_too_long_then_the_report_says_so() {
        for image in [
            Png::default().chunk(b"zTXt", b"Title\0\0no packed data"),
            Png::default().packed_text("Title", &"a".repeat(11 * 1024 * 1024)),
        ] {
            let report = check(image.build());

            assert_eq!(report.findings, []);
            assert_eq!(report.not_checked, [Gap::UnreadableProperties]);
        }
    }
}

/// Photos in the format of newer phones.
mod given_a_heic_file {
    use super::*;

    /// Returns what a phone wrote.
    fn phone_data() -> Vec<u8> {
        let mut fields = vec![text(Tag::Model, "Phone 9")];
        fields.extend(place(([54, 30, 0], "N"), ([7, 15, 0], "E")));
        camera_data(&fields)
    }

    #[test]
    fn when_the_phone_wrote_the_place_then_it_is_found_wherever_the_data_is() {
        let photo = || Heif::default().exif(&phone_data());
        for content in [photo().build(), photo().with_data_in_list().build()] {
            let report = check(content);

            assert_eq!(report.file_kind, FileKind::Image);
            assert_eq!(location(&report), Some((54.5, 7.25)));
            assert_eq!(properties(&report), [(PropertyName::Camera, "Phone 9")]);
            assert_eq!(report.not_checked, []);
        }
    }

    #[test]
    fn when_a_program_added_a_list_of_properties_then_they_are_found() {
        let list = xmp("photoshop:City='Husum'");
        let report = check(Heif::default().exif(&phone_data()).xmp(&list).build());

        assert_eq!(
            properties(&report),
            [
                (PropertyName::PlaceName, "Husum"),
                (PropertyName::Camera, "Phone 9")
            ]
        );
    }

    #[test]
    fn when_it_holds_a_preview_and_a_video_then_the_report_says_so() {
        let report = check(
            Heif::default()
                .with_preview()
                .behind(b"mpvd", b"video")
                .build(),
        );

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::DataBehindImage, Gap::Preview]);
    }

    #[test]
    fn when_the_properties_are_packed_or_nonsense_then_the_report_says_so() {
        let packed = Heif::default().item(b"mime", b"application/rdf+xml\0deflate\0", b"packed");
        let nonsense = Heif::default().item(b"Exif", b"", b"\xFF\xFF\xFF\xFF");

        for photo in [packed, nonsense] {
            let report = check(photo.build());

            assert_eq!(report.findings, []);
            assert_eq!(report.not_checked, [Gap::UnreadableProperties]);
        }
    }

    #[test]
    fn when_it_ends_before_its_list_then_it_is_damaged() {
        let mut content = Heif::default().exif(&phone_data()).build();
        content.truncate(60);

        assert!(matches!(check_bytes(content), Err(CheckError::Damaged(_))));
    }

    #[test]
    fn when_it_ends_before_the_data_then_the_report_says_so() {
        let mut content = Heif::default().exif(&phone_data()).build();
        content.truncate(content.len() - 10);
        let report = check(content);

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::UnreadableProperties]);
    }

    #[test]
    fn when_a_video_starts_the_same_way_then_it_is_no_image() {
        let video = b"\0\0\0\x18ftypmp42\0\0\0\0isommp42\0\0\0\x08mdat";

        assert!(matches!(
            check_bytes(video.to_vec()),
            Err(CheckError::Unsupported)
        ));
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20)
        ) {
            let mut content = Heif::default().exif(&phone_data()).with_preview().build();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }
    }
}

/// An image without anything besides the picture.
mod given_a_plain_image {
    use super::*;

    #[test]
    fn when_it_is_checked_then_nothing_is_found_and_all_checks_are_named() {
        for content in [
            Jpeg::default().build(),
            Png::default().build(),
            Heif::default().build(),
        ] {
            let report = check(content);

            assert_eq!(report.findings, []);
            assert_eq!(report.not_checked, []);
            assert_eq!(report.checked, [CheckId::Location, CheckId::Properties]);
        }
    }
}

/// Images that can't be read, or only in part.
mod given_a_damaged_image {
    use super::*;

    /// Returns a photo with a name and a place.
    fn photo() -> Vec<u8> {
        Jpeg::default()
            .field(text(Tag::Artist, "Erika Muster"))
            .location(([54, 30, 0], "N"), ([7, 15, 0], "E"))
            .build()
    }

    #[test]
    fn when_it_ends_before_the_picture_then_it_is_damaged() {
        for content in [photo(), Png::default().text("Author", "A").build()] {
            let cut = content[..40].to_vec();

            assert!(matches!(check_bytes(cut), Err(CheckError::Damaged(_))));
        }
    }

    #[test]
    fn when_it_ends_in_the_picture_then_everything_is_found() {
        let mut content = photo();
        content.truncate(content.len() - 10);

        assert_eq!(check(content).findings.len(), 2);
    }

    #[test]
    fn when_the_camera_data_is_nonsense_then_the_report_says_so() {
        let report = check(Jpeg::default().segment(0xE1, b"Exif\0\0nonsense").build());

        assert_eq!(report.findings, []);
        assert_eq!(report.not_checked, [Gap::UnreadableProperties]);
    }

    proptest! {
        #[test]
        fn when_random_bytes_are_changed_then_the_check_ends(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..20)
        ) {
            let mut content = photo();
            for (place, byte) in changes {
                let place = place.index(content.len());
                content[place] = byte;
            }
            // Any answer is fine as long as there is one
            drop(check_bytes(content));
        }
    }
}
