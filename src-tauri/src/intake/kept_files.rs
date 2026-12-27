//! The files in the list of the window. Only this side knows where they are.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use checks::Secrets;

use super::added_file::AddedFile;
use crate::checking::RunningCheck;

/// Keeps the files until the user removes them.
#[derive(Default)]
pub struct KeptFiles(Mutex<Kept>);

/// The files, and the number of the next one.
#[derive(Default)]
struct Kept {
    /// The number that no file had yet.
    next_number: u32,
    /// The files by their number.
    files: HashMap<u32, KeptFile>,
}

/// A file in the list.
struct KeptFile {
    /// Where it is.
    path: PathBuf,
    /// Its latest check. Dropping it stops it.
    check: Option<RunningCheck>,
    /// The secrets that its latest check found.
    secrets: Secrets,
}

impl KeptFiles {
    /// Keeps the files at `paths` and numbers them in their order.
    pub fn add(&self, paths: Vec<PathBuf>) -> Vec<AddedFile> {
        let mut kept = self.lock();
        paths
            .into_iter()
            .map(|path| {
                let number = kept.next_number;
                kept.next_number += 1;
                let name = display_name(&path);
                let file = KeptFile {
                    path,
                    check: None,
                    secrets: Secrets::default(),
                };
                kept.files.insert(number, file);
                AddedFile { number, name }
            })
            .collect()
    }

    /// Returns where a file is, if it is still kept.
    pub fn path(&self, number: u32) -> Option<PathBuf> {
        self.lock().files.get(&number).map(|file| file.path.clone())
    }

    /// Keeps the secrets of a file until it is checked again or removed.
    pub fn keep_secrets(&self, number: u32, secrets: Secrets) {
        if let Some(file) = self.lock().files.get_mut(&number) {
            file.secrets = secrets;
        }
    }

    /// Returns one secret of a file, if both are still kept.
    pub fn secret(&self, number: u32, secret: u32) -> Option<String> {
        let kept = self.lock();
        let secret = kept.files.get(&number)?.secrets.get(secret)?;
        Some(secret.to_owned())
    }

    /// Starts a check with `start`, which gets the path of the file. An earlier check of it is stopped, and
    /// the secrets it found are forgotten.
    ///
    /// Nothing happens when the file was removed meanwhile.
    pub fn check(&self, number: u32, start: impl FnOnce(PathBuf) -> RunningCheck) {
        if let Some(file) = self.lock().files.get_mut(&number) {
            file.secrets = Secrets::default();
            file.check = Some(start(file.path.clone()));
        }
    }

    /// Forgets files and stops their checks. The files on the disk stay as they are.
    pub fn remove(&self, numbers: &[u32]) {
        let mut kept = self.lock();
        for number in numbers {
            kept.files.remove(number);
        }
    }

    /// Returns the files. A panic elsewhere can't leave them half changed, so it doesn't matter here.
    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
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
    //! Tests of the names and numbers of files, and when their checks stop.

    use std::future::pending;
    use std::sync::{Arc, Weak};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use super::*;

    /// Returns a check that never ends by itself, and something that is gone once it stopped.
    fn endless_check() -> (RunningCheck, Weak<()>) {
        let held = Arc::new(());
        let watch = Arc::downgrade(&held);
        let check = RunningCheck::spawn(async move {
            let _held = held;
            pending::<()>().await;
        });
        (check, watch)
    }

    /// Returns whether the check behind `watch` stops within a few seconds.
    fn stops(watch: &Weak<()>) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if watch.upgrade().is_none() {
                return true;
            }
            sleep(Duration::from_millis(5));
        }
        false
    }

    /// Files in two folders.
    mod given_two_files_with_the_same_name {
        use super::*;

        #[test]
        fn when_they_are_added_then_both_show_their_name_and_have_different_numbers() {
            let files =
                KeptFiles::default().add(vec![r"C:\a\offer.pdf".into(), r"C:\b\offer.pdf".into()]);

            assert_eq!(files[0].name, "offer.pdf");
            assert_eq!(files[1].name, "offer.pdf");
            assert_ne!(files[0].number, files[1].number);
        }
    }

    /// A path that has no file name.
    mod given_a_drive {
        use super::*;

        #[test]
        fn when_it_is_added_then_the_whole_path_is_its_name() {
            assert_eq!(
                KeptFiles::default().add(vec![r"C:\".into()])[0].name,
                r"C:\"
            );
        }
    }

    /// A file with a secret.
    mod given_a_file_with_a_secret {
        use super::*;

        /// Returns the kept file and its number.
        fn kept_file() -> (KeptFiles, u32) {
            let report = checks::check_bytes(b"password=hunter2".to_vec()).unwrap();
            let files = KeptFiles::default();
            let number = files.add(vec!["server.log".into()])[0].number;
            files.keep_secrets(number, report.secrets);
            (files, number)
        }

        #[test]
        fn when_it_is_asked_for_then_only_this_one_is_there() {
            let (files, number) = kept_file();

            assert_eq!(files.secret(number, 0).as_deref(), Some("hunter2"));
            assert_eq!(files.secret(number, 1), None);
            assert_eq!(files.secret(number + 1, 0), None);
        }

        #[test]
        fn when_the_file_is_removed_or_checked_again_then_it_is_forgotten() {
            let (files, number) = kept_file();
            files.check(number, |_| endless_check().0);
            assert_eq!(files.secret(number, 0), None);

            let (files, number) = kept_file();
            files.remove(&[number]);
            assert_eq!(files.secret(number, 0), None);
        }
    }

    /// A file that is being checked.
    mod given_a_running_check {
        use super::*;

        /// Returns the kept file, its number and what is gone once its check stopped.
        fn kept_file() -> (KeptFiles, u32, Weak<()>) {
            let files = KeptFiles::default();
            let number = files.add(vec!["offer.pdf".into()])[0].number;
            let (check, watch) = endless_check();
            files.check(number, |_| check);
            (files, number, watch)
        }

        #[test]
        fn when_the_file_is_checked_again_then_the_first_check_stops_and_the_path_is_the_same() {
            let (files, number, first) = kept_file();
            let (check, second) = endless_check();

            files.check(number, |path| {
                assert_eq!(path, Path::new("offer.pdf"));
                check
            });

            assert!(stops(&first));
            assert!(second.upgrade().is_some());
        }

        #[test]
        fn when_the_file_is_removed_then_its_check_stops_and_no_other_starts() {
            let (files, number, check) = kept_file();

            files.remove(&[number]);

            assert!(stops(&check));
            assert_eq!(files.path(number), None);
            files.check(number, |_| unreachable!("the file is gone"));
        }
    }
}
