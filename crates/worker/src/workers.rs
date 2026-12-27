//! The side of the app.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tracing::warn;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::ARGUMENT;
use crate::error::WorkerError;
use crate::job::Job;
use crate::message::encode_path;
use crate::outcome::Outcome;

/// The longest answer that is read, in bytes. A real report is far smaller.
const LONGEST_ANSWER: u64 = 32 * 1024 * 1024;

/// What a worker may use.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The most memory, in bytes.
    pub memory: usize,
    /// The longest time.
    pub time: Duration,
    /// How many workers run at once. Further files wait.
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
    /// Prepares workers that run `program` within `limits`. It has to call [`crate::serve`] when it
    /// gets [`ARGUMENT`].
    #[must_use]
    pub fn new(program: PathBuf, limits: Limits) -> Self {
        Self {
            program,
            limits,
            free: Semaphore::new(limits.at_once),
        }
    }

    /// Checks the file at `path` as soon as a worker is free. Whatever the file does to its worker,
    /// there is an outcome.
    pub async fn check(&self, path: &Path) -> Outcome {
        self.run(path).await.unwrap_or_else(|cause| {
            warn!(%cause, "A worker gave no answer");
            Outcome::Failure {
                failure: cause.kind(),
            }
        })
    }

    /// Runs a worker for the file at `path` and returns its answer.
    async fn run(&self, path: &Path) -> Result<Outcome, WorkerError> {
        let _permit = self.free.acquire().await?;
        let mut child = Command::new(&self.program)
            .arg(ARGUMENT)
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
async fn talk(child: &mut Child, path: &Path) -> Result<Outcome, WorkerError> {
    let answer = exchange(child.stdin.take(), child.stdout.take(), path)
        .await
        .map_err(WorkerError::BrokeOff);
    let status = child.wait().await.map_err(WorkerError::BrokeOff)?;
    if !status.success() {
        return Err(WorkerError::Stopped(status));
    }
    serde_json::from_slice(&answer?).map_err(WorkerError::Answer)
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
