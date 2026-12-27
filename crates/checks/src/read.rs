//! Reads files from the disk.

use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::Path;

use crate::error::CheckError;

/// The largest file that is read, in bytes. The whole file has to fit into the memory of a worker.
const LARGEST_FILE: u64 = 500 * 1024 * 1024;

/// Returns the content of the file at `path`.
///
/// # Errors
///
/// Fails when Windows can't read it, it is a folder or it is too large.
pub fn read_file(path: &Path) -> Result<Vec<u8>, CheckError> {
    read_up_to(path, LARGEST_FILE)
}

/// Returns the first `length` bytes of the file at `path`, and all of its content to read it bit by bit.
///
/// # Errors
///
/// Fails when Windows can't read it or it is a folder.
pub fn open_file(path: &Path, length: usize) -> Result<(Vec<u8>, impl Read), CheckError> {
    if fs::metadata(path)?.is_dir() {
        return Err(CheckError::Folder);
    }
    let mut file = File::open(path)?;
    let mut start = Vec::new();
    file.by_ref().take(length as u64).read_to_end(&mut start)?;
    let content = Cursor::new(start.clone()).chain(file);
    Ok((start, content))
}

/// Returns the content of the file at `path` if it has at most `limit` bytes.
///
/// # Errors
///
/// Fails when Windows can't read it, it is a folder or it is larger.
fn read_up_to(path: &Path, limit: u64) -> Result<Vec<u8>, CheckError> {
    let metadata = fs::metadata(path)?;
    if metadata.is_dir() {
        return Err(CheckError::Folder);
    }
    if metadata.len() > limit {
        return Err(CheckError::TooLarge);
    }
    let mut content = Vec::new();
    // The file may have grown since its size was read
    File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut content)?;
    if content.len() as u64 > limit {
        return Err(CheckError::TooLarge);
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    //! Tests which files can be read, and what is said about the others.

    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    use tempfile::tempdir;

    use super::*;
    use crate::error::FailureKind;

    /// Returns why the file at `path` can't be read with a limit of 4 bytes.
    fn failure(path: &Path) -> FailureKind {
        read_up_to(path, 4).unwrap_err().kind()
    }

    /// A file of 4 bytes and a limit of 4 bytes.
    mod given_a_file_as_large_as_the_limit {
        use super::*;

        #[test]
        fn when_it_is_read_then_all_of_it_is_there() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("offer.pdf");
            fs::write(&path, "1234").unwrap();

            assert_eq!(read_up_to(&path, 4).unwrap(), b"1234");
        }
    }

    /// A file of 5 bytes and a limit of 4 bytes.
    mod given_a_file_over_the_limit {
        use super::*;

        #[test]
        fn when_it_is_read_then_it_is_too_large() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("offer.pdf");
            fs::write(&path, "12345").unwrap();

            assert_eq!(failure(&path), FailureKind::TooLarge);
        }
    }

    /// Paths without a file that can be read.
    mod given_no_readable_file {
        use super::*;

        #[test]
        fn when_there_is_nothing_then_it_is_not_found() {
            let folder = tempdir().unwrap();

            assert_eq!(
                failure(&folder.path().join("gone.pdf")),
                FailureKind::NotFound
            );
        }

        #[test]
        fn when_it_is_a_folder_then_that_is_said() {
            let folder = tempdir().unwrap();

            assert_eq!(failure(folder.path()), FailureKind::Folder);
        }

        #[test]
        fn when_another_program_locks_it_then_it_is_in_use() {
            let folder = tempdir().unwrap();
            let path = folder.path().join("open.pdf");
            fs::write(&path, "1234").unwrap();
            let _lock = OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&path)
                .unwrap();

            assert_eq!(failure(&path), FailureKind::InUse);
        }
    }
}
