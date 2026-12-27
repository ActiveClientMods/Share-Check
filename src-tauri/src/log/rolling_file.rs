//! A file that starts anew when it is full.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A file that is moved aside when it is full. Only some of the older files are kept.
///
/// The older files of `share-check.log` are `share-check.1.log`, `share-check.2.log` and so on, with
/// the newest first.
pub struct RollingFile {
    /// Where the file is.
    path: PathBuf,
    /// The open file.
    file: File,
    /// How many bytes are in it.
    length: u64,
    /// The most bytes in one file.
    largest: u64,
    /// How many older files are kept.
    kept: u32,
}

impl RollingFile {
    /// Opens the file at `path` and keeps what is in it. Creates its folder when it is missing.
    ///
    /// # Errors
    ///
    /// Fails when the file or its folder can't be created or written to.
    pub fn open(path: PathBuf, largest: u64, kept: u32) -> io::Result<Self> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let file = open_at_end(&path)?;
        let length = file.metadata()?.len();
        Ok(Self {
            path,
            file,
            length,
            largest,
            kept,
        })
    }

    /// Moves the file aside and starts an empty one. The oldest file is replaced.
    fn roll(&mut self) -> io::Result<()> {
        for number in (1..self.kept).rev() {
            let older = self.older_path(number);
            if older.exists() {
                fs::rename(older, self.older_path(number + 1))?;
            }
        }
        fs::rename(&self.path, self.older_path(1))?;
        self.file = open_at_end(&self.path)?;
        self.length = 0;
        Ok(())
    }

    /// Returns where the older file with this `number` is.
    fn older_path(&self, number: u32) -> PathBuf {
        self.path.with_extension(format!("{number}.log"))
    }
}

/// Opens the file at `path` to write at its end, and creates it when it is missing.
fn open_at_end(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

impl Write for RollingFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.length > 0 && self.length + bytes.len() as u64 > self.largest {
            self.roll()?;
        }
        let written = self.file.write(bytes)?;
        self.length += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    //! Tests that the files stay small and few.

    use tempfile::{TempDir, tempdir};

    use super::*;

    /// Returns a file of at most 4 bytes that keeps two older ones, and the folder it is in.
    fn small_file() -> (RollingFile, TempDir) {
        let folder = tempdir().unwrap();
        let path = folder.path().join("logs").join("app.log");
        (RollingFile::open(path, 4, 2).unwrap(), folder)
    }

    /// Returns what the file with this `name` holds.
    fn content(folder: &TempDir, name: &str) -> String {
        fs::read_to_string(folder.path().join("logs").join(name)).unwrap()
    }

    /// A file with some room left.
    mod given_a_file_with_room {
        use super::*;

        #[test]
        fn when_an_entry_fits_exactly_then_it_stays_one_file() {
            let (mut file, folder) = small_file();
            file.write_all(b"ab").unwrap();
            file.write_all(b"cd").unwrap();

            assert_eq!(content(&folder, "app.log"), "abcd");
            assert!(!file.older_path(1).exists());
        }

        #[test]
        fn when_the_app_starts_again_then_it_continues_the_file() {
            let (mut file, folder) = small_file();
            file.write_all(b"abc").unwrap();
            let path = file.path.clone();
            drop(file);

            let mut file = RollingFile::open(path, 4, 2).unwrap();
            file.write_all(b"d").unwrap();
            file.write_all(b"e").unwrap();

            assert_eq!(content(&folder, "app.1.log"), "abcd");
            assert_eq!(content(&folder, "app.log"), "e");
        }
    }

    /// A file that gets more than it may hold.
    mod given_a_full_file {
        use super::*;

        #[test]
        fn when_more_comes_then_only_the_newest_files_are_kept() {
            let (mut file, folder) = small_file();
            for entry in ["1111", "2222", "3333", "4444"] {
                file.write_all(entry.as_bytes()).unwrap();
            }

            assert_eq!(content(&folder, "app.log"), "4444");
            assert_eq!(content(&folder, "app.1.log"), "3333");
            assert_eq!(content(&folder, "app.2.log"), "2222");
            assert!(!file.older_path(3).exists());
        }

        #[test]
        fn when_one_entry_is_too_long_then_it_gets_a_file_of_its_own() {
            let (mut file, folder) = small_file();
            file.write_all(b"too long").unwrap();
            file.write_all(b"ab").unwrap();

            assert_eq!(content(&folder, "app.1.log"), "too long");
            assert_eq!(content(&folder, "app.log"), "ab");
        }
    }

    /// A place where no folder can be.
    mod given_a_file_in_the_way {
        use super::*;

        #[test]
        fn when_the_log_is_opened_then_it_fails() {
            let folder = tempdir().unwrap();
            let blocked = folder.path().join("logs");
            fs::write(&blocked, "").unwrap();

            assert!(RollingFile::open(blocked.join("app.log"), 4, 2).is_err());
        }
    }
}
