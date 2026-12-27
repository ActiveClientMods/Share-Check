//! The side of the worker.

use std::io::{self, Read, Write};
use std::path::Path;

use checks::{CheckError, Options, Report};
use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};

use crate::answer::Answer;
use crate::message::decode_path;
use crate::outcome::Outcome;
use crate::picture::encode_picture;
use crate::task::Task;

/// Does `task` with the file whose path arrives on the standard input, and writes the answer to the
/// standard output. It uses `check` or `draw_page` for that.
///
/// The path arrives only after the limits are set, so nothing is read without them. Nothing arrives
/// when the app ended meanwhile, and then there is nothing to do.
///
/// # Errors
///
/// Fails when the app can't be talked to.
pub fn serve(
    task: Task,
    check: impl FnOnce(&Path, Options) -> Result<Report, CheckError>,
    draw_page: impl FnOnce(&Path, u32) -> Result<Vec<u8>, CheckError>,
) -> io::Result<()> {
    keep_crashes_private();
    let mut message = Vec::new();
    io::stdin().read_to_end(&mut message)?;
    let Some(path) = decode_path(&message) else {
        return Ok(());
    };
    let answer = match task {
        Task::Check(options) => {
            serde_json::to_vec(&Answer::from(Outcome::from(check(&path, options))))
        }
        Task::DrawPage(number) => encode_picture(draw_page(&path, number)),
    }?;
    let mut output = io::stdout().lock();
    output.write_all(&answer)?;
    output.flush()
}

/// Stops Windows from reporting a crash of this process. A report can hold parts of the memory, and
/// with it the content of the file.
fn keep_crashes_private() {
    // SAFETY: The call only changes a setting of this process.
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    }
}
