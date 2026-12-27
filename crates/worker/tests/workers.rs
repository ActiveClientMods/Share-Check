//! Tests that every file gets an outcome, whatever it does to its worker.

use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use checks::{FailureKind, Options};
use tempfile::{TempDir, tempdir};
use test_files::pdf::{Page, bomb, build};
use tokio::time::timeout;
use worker::{Limits, Outcome, Workers};

/// The program that is a good worker.
const PROGRAM: &str = env!("CARGO_BIN_EXE_test-worker");

/// Limits that a test reaches quickly.
const SMALL: Limits = Limits {
    memory: 128 * 1024 * 1024,
    time: Duration::from_secs(20),
    at_once: 2,
};

/// Returns a folder with the document `offer.pdf`, and the path of the document.
#[expect(clippy::unwrap_used, reason = "only tests use it")]
fn folder_with_document() -> (TempDir, PathBuf) {
    let folder = tempdir().unwrap();
    let path = folder.path().join("offer.pdf");
    fs::write(&path, build(vec![Page::new().text(72.0, 700.0, "Offer")])).unwrap();
    (folder, path)
}

/// Returns workers that all misbehave in this `way`, and the folder their program is in.
#[expect(clippy::unwrap_used, reason = "only tests use it")]
fn bad_workers(way: &str, limits: Limits) -> (Workers, TempDir) {
    let folder = tempdir().unwrap();
    let program = folder.path().join(way).with_extension("exe");
    fs::copy(PROGRAM, &program).unwrap();
    (Workers::new(program, limits), folder)
}

/// Returns the outcome when a worker misbehaves in this `way`.
async fn outcome_of(way: &str) -> Outcome {
    let (_folder, path) = folder_with_document();
    let (workers, _program) = bad_workers(way, SMALL);
    workers.check(&path, Options::default()).await
}

/// Returns the outcome of a check that failed because of `failure`.
fn failed(failure: FailureKind) -> Outcome {
    Outcome::Failure { failure }
}

/// Files that can be checked, and some that can't.
mod given_good_workers {
    use super::*;

    #[tokio::test]
    async fn when_a_document_is_checked_then_its_report_arrives() {
        let (_folder, path) = folder_with_document();

        let outcome = Workers::new(PROGRAM.into(), SMALL)
            .check(&path, Options::default())
            .await;

        assert!(matches!(outcome, Outcome::Report { .. }), "got {outcome:?}");
    }

    #[tokio::test]
    async fn when_a_log_has_a_secret_then_it_arrives_beside_the_report() {
        let folder = tempdir().unwrap();
        let path = folder.path().join("server.log");
        fs::write(&path, "password=hunter2").unwrap();

        let outcome = Workers::new(PROGRAM.into(), SMALL)
            .check(&path, Options::default())
            .await;

        let Outcome::Report { report } = outcome else {
            panic!("got {outcome:?}");
        };
        assert_eq!(report.secrets.get(0), Some("hunter2"));
    }

    #[tokio::test]
    async fn when_the_file_is_gone_then_that_arrives() {
        let (folder, _path) = folder_with_document();
        let workers = Workers::new(PROGRAM.into(), SMALL);

        let outcome = workers
            .check(&folder.path().join("gone.pdf"), Options::default())
            .await;

        assert_eq!(outcome, failed(FailureKind::NotFound));
    }
}

/// Pages that can be drawn, and some that can't.
mod given_a_page_to_draw {
    use super::*;

    #[tokio::test]
    async fn when_the_worker_is_good_then_its_picture_arrives() {
        let (_folder, path) = folder_with_document();

        let picture = Workers::new(PROGRAM.into(), SMALL)
            .draw_page(&path, 1)
            .await;

        assert!(picture.unwrap().starts_with(b"\x89PNG"));
    }

    #[tokio::test]
    async fn when_the_document_has_no_such_page_then_that_arrives() {
        let (_folder, path) = folder_with_document();
        let workers = Workers::new(PROGRAM.into(), SMALL);

        assert_eq!(
            workers.draw_page(&path, 2).await,
            Err(FailureKind::NotFound)
        );
    }

    #[tokio::test]
    async fn when_the_worker_crashes_or_answers_nonsense_then_there_is_a_reason() {
        let (_folder, path) = folder_with_document();
        for (way, reason) in [
            ("panic", FailureKind::Stopped),
            ("wrong-answer", FailureKind::Internal),
        ] {
            let (workers, _program) = bad_workers(way, SMALL);

            assert_eq!(workers.draw_page(&path, 1).await, Err(reason), "{way}");
        }
    }

    #[tokio::test]
    async fn when_all_workers_check_files_then_the_page_doesnt_wait() {
        let (_folder, path) = folder_with_document();
        let none_free = Limits {
            at_once: 0,
            ..SMALL
        };

        let picture = Workers::new(PROGRAM.into(), none_free)
            .draw_page(&path, 1)
            .await;

        assert!(picture.is_ok(), "got {picture:?}");
    }
}

/// A document of a few kilobytes that unpacks to 4 GB.
mod given_a_bomb {
    use super::*;

    #[tokio::test]
    async fn when_it_is_checked_then_its_worker_is_stopped() {
        let folder = tempdir().unwrap();
        let path = folder.path().join("bomb.pdf");
        fs::write(&path, bomb().unwrap()).unwrap();

        let outcome = Workers::new(PROGRAM.into(), Limits::default())
            .check(&path, Options::default())
            .await;

        assert_eq!(outcome, failed(FailureKind::Stopped));
    }
}

/// Workers that end in the middle.
mod given_a_worker_that_crashes {
    use super::*;

    #[tokio::test]
    async fn when_it_needs_too_much_memory_then_it_stopped() {
        assert_eq!(
            outcome_of("fill-memory").await,
            failed(FailureKind::Stopped)
        );
    }

    #[tokio::test]
    async fn when_its_stack_is_full_then_it_stopped() {
        assert_eq!(outcome_of("fill-stack").await, failed(FailureKind::Stopped));
    }

    #[tokio::test]
    async fn when_it_panics_then_it_stopped() {
        assert_eq!(outcome_of("panic").await, failed(FailureKind::Stopped));
    }
}

/// Workers that end well but say nonsense.
mod given_a_worker_with_a_wrong_answer {
    use super::*;

    #[tokio::test]
    async fn when_the_answer_arrives_then_it_is_a_mistake_of_the_app() {
        assert_eq!(
            outcome_of("wrong-answer").await,
            failed(FailureKind::Internal)
        );
    }
}

/// Workers that never end.
mod given_a_worker_that_hangs {
    use super::*;

    /// Limits that stop a worker that hangs after a moment.
    const SHORT: Limits = Limits {
        time: Duration::from_millis(500),
        ..SMALL
    };

    /// Waits until the program of these workers doesn't run any more.
    #[expect(clippy::unwrap_used, reason = "only tests use it")]
    fn wait_until_stopped(program: &TempDir) {
        // Windows deletes a program only when it doesn't run any more, which takes a moment
        let program = program.path().join("hang.exe");
        assert!(program.try_exists().unwrap());
        let end = Instant::now() + Duration::from_secs(10);
        while fs::remove_file(&program).is_err() {
            assert!(Instant::now() < end, "the worker still runs");
            sleep(Duration::from_millis(20));
        }
    }

    #[tokio::test]
    async fn when_the_check_is_given_up_then_it_is_stopped_and_the_next_file_can_start() {
        let (_folder, path) = folder_with_document();
        let one_at_once = Limits {
            at_once: 1,
            ..SMALL
        };
        let (workers, program) = bad_workers("hang", one_at_once);

        let given_up = timeout(
            Duration::from_millis(500),
            workers.check(&path, Options::default()),
        )
        .await;

        assert!(given_up.is_err(), "got {given_up:?}");
        wait_until_stopped(&program);
        // Without a free place this would wait forever
        let next = timeout(
            Duration::from_secs(5),
            workers.check(&path, Options::default()),
        )
        .await;
        assert_eq!(next, Ok(failed(FailureKind::Internal)));
    }

    #[tokio::test]
    async fn when_its_time_is_over_then_it_is_stopped() {
        let (_folder, path) = folder_with_document();
        let (workers, program) = bad_workers("hang", SHORT);

        let outcome = workers.check(&path, Options::default()).await;

        assert_eq!(outcome, failed(FailureKind::TimedOut));
        wait_until_stopped(&program);
    }

    #[tokio::test]
    async fn when_more_files_come_than_workers_then_they_wait() {
        let (_folder, path) = folder_with_document();
        let (workers, _program) = bad_workers("hang", SHORT);
        let start = Instant::now();

        let outcomes = tokio::join!(
            workers.check(&path, Options::default()),
            workers.check(&path, Options::default()),
            workers.check(&path, Options::default())
        );

        let expected = failed(FailureKind::TimedOut);
        assert_eq!(outcomes, (expected.clone(), expected.clone(), expected));
        // Two run at once, so the third needs a second round
        assert!(start.elapsed() >= 2 * SHORT.time);
    }
}

/// A program that isn't there.
mod given_no_program {
    use super::*;

    #[tokio::test]
    async fn when_a_file_is_checked_then_it_is_a_mistake_of_the_app() {
        let (folder, path) = folder_with_document();
        let workers = Workers::new(folder.path().join("gone.exe"), SMALL);

        assert_eq!(
            workers.check(&path, Options::default()).await,
            failed(FailureKind::Internal)
        );
    }
}
