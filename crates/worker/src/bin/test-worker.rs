//! Stands in for the app in the tests of this crate, and is never shipped.
//!
//! It is a worker like the app. A copy of it with another name, such as `hang.exe`, misbehaves as a
//! hostile file could make a real worker do.

use std::ffi::OsStr;
use std::path::Path;
use std::{env, hint, io, thread};

use checks::{CheckError, Report, check_file};

/// Runs as a worker, good or bad.
///
/// # Errors
///
/// Fails when the test can't be talked to.
fn main() -> io::Result<()> {
    let program = env::current_exe()?;
    match program.file_stem().and_then(OsStr::to_str) {
        Some("hang") => worker::serve(hang),
        Some("fill-memory") => worker::serve(fill_memory),
        Some("fill-stack") => worker::serve(fill_stack),
        Some("panic") => worker::serve(panic),
        Some("wrong-answer") => worker::serve(answer_wrongly),
        _ => worker::serve(check_file),
    }
}

/// Never ends.
fn hang(_path: &Path) -> Result<Report, CheckError> {
    loop {
        thread::park();
    }
}

/// Uses more and more memory until there is none left.
fn fill_memory(_path: &Path) -> Result<Report, CheckError> {
    let mut blocks = Vec::new();
    loop {
        blocks.push(vec![1_u8; 16 * 1024 * 1024]);
        hint::black_box(&blocks);
    }
}

/// Calls itself until the stack is full.
#[expect(
    unconditional_recursion,
    clippy::only_used_in_recursion,
    reason = "it is meant to never end"
)]
fn fill_stack(path: &Path) -> Result<Report, CheckError> {
    let block = hint::black_box([1_u8; 1024]);
    let result = fill_stack(path);
    hint::black_box(block);
    result
}

/// Panics.
#[expect(clippy::panic, reason = "it is meant to panic")]
fn panic(_path: &Path) -> Result<Report, CheckError> {
    panic!("on purpose")
}

/// Writes something else before the real answer.
fn answer_wrongly(path: &Path) -> Result<Report, CheckError> {
    println!("Erika Muster");
    check_file(path)
}
