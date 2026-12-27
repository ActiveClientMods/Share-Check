//! Files that come before the window can show them.

use std::mem;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Keeps files until the window is ready.
#[derive(Default)]
pub struct WaitingFiles(Mutex<Waiting>);

/// The files that wait, and whether they still have to.
#[derive(Default)]
struct Waiting {
    /// Whether the window can show files.
    is_window_ready: bool,
    /// The files, oldest first.
    paths: Vec<PathBuf>,
}

impl WaitingFiles {
    /// Returns the files that can be shown now. These are `paths`, or none while the window isn't ready.
    pub fn pass_or_keep(&self, paths: Vec<PathBuf>) -> Vec<PathBuf> {
        let mut waiting = self.lock();
        if waiting.is_window_ready {
            return paths;
        }
        waiting.paths.extend(paths);
        Vec::new()
    }

    /// Notes that the window is ready and returns the files that waited for it.
    pub fn release(&self) -> Vec<PathBuf> {
        let mut waiting = self.lock();
        waiting.is_window_ready = true;
        mem::take(&mut waiting.paths)
    }

    /// Returns the files. A panic elsewhere can't leave them half changed, so it doesn't matter here.
    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    //! Tests that no file gets lost while the window starts.

    use super::*;

    /// Files that were added while the window started.
    mod given_files_before_the_window_is_ready {
        use super::*;

        #[test]
        fn when_it_becomes_ready_then_it_gets_all_of_them_once() {
            let files = WaitingFiles::default();
            assert!(files.pass_or_keep(vec!["a.pdf".into()]).is_empty());
            assert!(files.pass_or_keep(vec!["b.pdf".into()]).is_empty());

            assert_eq!(
                files.release(),
                [PathBuf::from("a.pdf"), PathBuf::from("b.pdf")]
            );
            assert!(files.release().is_empty());
        }
    }

    /// A window that can show files.
    mod given_a_ready_window {
        use super::*;

        #[test]
        fn when_a_file_is_added_then_it_doesnt_wait() {
            let files = WaitingFiles::default();
            files.release();

            assert_eq!(
                files.pass_or_keep(vec!["a.pdf".into()]),
                [PathBuf::from("a.pdf")]
            );
        }
    }
}
