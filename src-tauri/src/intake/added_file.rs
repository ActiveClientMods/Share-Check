//! What the window learns about a file it got.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use serde::Serialize;
use ts_rs::TS;

/// A file that was handed to the app.
///
/// The window gets the name to show it, but not the path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AddedFile {
    /// Tells files apart, also when they have the same name.
    pub number: u32,
    /// The name of the file without its folder.
    pub name: String,
}

/// Gives every added file its own number while the app runs.
#[derive(Debug, Default)]
pub struct FileNumbers(AtomicU32);

impl FileNumbers {
    /// Numbers the files at `paths` in their order.
    pub fn add(&self, paths: &[impl AsRef<Path>]) -> Vec<AddedFile> {
        paths
            .iter()
            .map(|path| AddedFile {
                number: self.0.fetch_add(1, Ordering::Relaxed),
                name: display_name(path.as_ref()),
            })
            .collect()
    }
}

/// Returns the last part of `path`, or all of it when it has none, as in `C:\`.
fn display_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    //! Tests of the names and numbers of added files.

    use super::*;

    /// Files in two folders.
    mod given_two_files_with_the_same_name {
        use super::*;

        /// Adding both at once.
        mod when_they_are_added {
            use super::*;

            #[test]
            fn then_both_show_their_name_and_have_different_numbers() {
                let files = FileNumbers::default().add(&[r"C:\a\offer.pdf", r"C:\b\offer.pdf"]);

                assert_eq!(files[0].name, "offer.pdf");
                assert_eq!(files[1].name, "offer.pdf");
                assert_ne!(files[0].number, files[1].number);
            }
        }
    }

    /// A path that has no file name.
    mod given_a_drive {
        use super::*;

        /// Adding it like a file.
        mod when_it_is_added {
            use super::*;

            #[test]
            fn then_the_whole_path_is_its_name() {
                let files = FileNumbers::default().add(&[r"C:\"]);

                assert_eq!(files[0].name, r"C:\");
            }
        }
    }
}
