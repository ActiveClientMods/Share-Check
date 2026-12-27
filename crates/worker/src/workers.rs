//! The side of the app.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use checks::{FailureKind, Options};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tracing::warn;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::answer::Answer;
use crate::error::WorkerError;
use crate::job::Job;
use crate::message::encode_path;
use crate::outcome::Outcome;
use crate::picture::decode_picture;
use crate::task::Task;

/// The longest answer that is read, in bytes. A real report or picture is far smaller.
const LONGEST_ANSWER: u64 = 32 * 1024 * 1024;

/// What a worker may use.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The most memory, in bytes.
    pub memory: usize,
    /// The longest time.
    pub time: Duration,
    /// How many workers check files at once. Further files wait.
    pub at_once: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            memory: 1536 * 1024 * 1024,
            time: Duration::from_mins(1),
            at_once: 4,
        }
    }
}

/// Starts a worker for each file, a few at a time.
#[derive(Debug)]
pub struct Workers {
    /// The program that is started as a worker.
    program: PathBuf,
    /// What each worker may use.
    limits: Limits,
    /// Has a permit for each worker that may still start. Files get them in their order.
    free: Semaphore,
}

impl Workers {
    /// Prepares workers that run `program` within `limits`. It has to call [`crate::serve`] when its
    /// arguments hold a [`Task`].
    #[must_use]
    pub fn new(program: PathBuf, limits: Limits) -> Self {
        Self {
            program,
            limits,
            free: Semaphore::new(limits.at_once),
        }
    }

    /// Checks the file at `path` as soon as a worker is free and looks for what `options` say. Whatever the file does to its worker,
    /// there is an outcome.
    pub async fn check(&self, path: &Path, options: Options) -> Outcome {
        self.answer_check(path, options)
            .await
            .unwrap_or_else(|cause| {
                warn!(%cause, "A worker gave no answer");
                Outcome::Failure {
                    failure: cause.kind(),
                }
            })
    }

    /// Draws the page with this number of the file at `path` and returns it as a PNG file. It doesn't
    /// wait for files that are checked, as someone looks at the page now.
    ///
    /// # Errors
    ///
    /// Fails when the page can't be drawn, whatever the file does to its worker.
    pub async fn draw_page(&self, path: &Path, number: u32) -> Result<Vec<u8>, FailureKind> {
        self.answer_page(path, number)
            .await
            .unwrap_or_else(|cause| {
                warn!(%cause, "A worker drew no page");
                Err(cause.kind())
            })
    }

    /// Lets a worker check the file at `path` as soon as one is free, and reads its answer.
    async fn answer_check(&self, path: &Path, options: Options) -> Result<Outcome, WorkerError> {
        let _permit = self.free.acquire().await?;
        let answer = self.run(Task::Check(options), path).await?;
        serde_json::from_slice::<Answer>(&answer)
            .map(Outcome::from)
            .map_err(WorkerError::Answer)
    }

    /// Lets a worker draw a page and reads its answer.
    async fn answer_page(
        &self,
        path: &Path,
        number: u32,
    ) -> Result<Result<Vec<u8>, FailureKind>, WorkerError> {
        let answer = self.run(Task::DrawPage(number), path).await?;
        decode_picture(answer).map_err(WorkerError::Answer)
    }

    /// Runs a worker that does `task` with the file at `path` and returns its answer.
    async fn run(&self, task: Task, path: &Path) -> Result<Vec<u8>, WorkerError> {
        let mut child = Command::new(&self.program)
            .args(task.arguments())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // Messages about a crash can quote the file
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(WorkerError::Start)?;
        let job = Job::new(self.limits.memory).map_err(WorkerError::Limit)?;
        job.add(&child).map_err(WorkerError::Limit)?;
        // The job is dropped at the end, which stops a worker that still runs
        timeout(self.limits.time, talk(&mut child, path))
            .await
            .map_err(|_| WorkerError::TimedOut(self.limits.time))?
    }
}

/// Sends `path` to a worker and returns its answer.
async fn talk(child: &mut Child, path: &Path) -> Result<Vec<u8>, WorkerError> {
    let answer = exchange(child.stdin.take(), child.stdout.take(), path)
        .await
        .map_err(WorkerError::BrokeOff);
    let status = child.wait().await.map_err(WorkerError::BrokeOff)?;
    if !status.success() {
        return Err(WorkerError::Stopped(status));
    }
    answer
}

/// Writes `path` to a worker and reads until it closes its output.
async fn exchange(
    input: Option<ChildStdin>,
    output: Option<ChildStdout>,
    path: &Path,
) -> std::io::Result<Vec<u8>> {
    let mut answer = Vec::new();
    if let (Some(mut input), Some(output)) = (input, output) {
        input.write_all(&encode_path(path)).await?;
        // The worker starts when its input ends
        drop(input);
        output.take(LONGEST_ANSWER).read_to_end(&mut answer).await?;
    }
    Ok(answer)
}
