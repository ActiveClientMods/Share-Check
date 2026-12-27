//! The side of the worker.

use std::io::{self, Read, Write};
use std::path::Path;

use checks::{CheckError, Report};
use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};

use crate::message::decode_path;
use crate::outcome::Outcome;

/// Runs `check` on the file whose path arrives on the standard input, and writes the outcome to the
/// standard output.
///
/// The path arrives only after the limits are set, so nothing is read without them. Nothing arrives
/// when the app ended meanwhile, and then there is nothing to do.
///
/// # Errors
///
/// Fails when the app can't be talked to.
pub fn serve(check: impl FnOnce(&Path) -> Result<Report, CheckError>) -> io::Result<()> {
    keep_crashes_private();
    let mut message = Vec::new();
    io::stdin().read_to_end(&mut message)?;
    let Some(path) = decode_path(&message) else {
        return Ok(());
    };
    let outcome = Outcome::from(check(&path));
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, &outcome)?;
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
