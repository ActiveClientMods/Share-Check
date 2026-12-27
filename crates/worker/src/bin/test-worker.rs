//! Stands in for the app in the tests of this crate, and is never shipped.
//!
//! It is a worker like the app. A copy of it with another name, such as `hang.exe`, misbehaves as a
//! hostile file could make a real worker do.

use std::ffi::OsStr;
use std::path::Path;
use std::{env, hint, io, thread};

use checks::{CheckError, Options, Report, check_file, draw_page};
use worker::Task;

/// Runs as a worker, good or bad.
///
/// # Errors
///
/// Fails when the test can't be talked to.
fn main() -> io::Result<()> {
    let program = env::current_exe()?;
    let task =
        Task::from_arguments(env::args_os().skip(1)).unwrap_or(Task::Check(Options::default()));
    let serve = |check: fn(&Path, Options) -> Result<Report, CheckError>| {
        worker::serve(task, check, |path, number| {
            // A bad worker misbehaves in both tasks
            check(path, Options::default())?;
            draw_page(path, number)
        })
    };
    match program.file_stem().and_then(OsStr::to_str) {
        Some("hang") => serve(hang),
        Some("fill-memory") => serve(fill_memory),
        Some("fill-stack") => serve(fill_stack),
        Some("panic") => serve(panic),
        Some("wrong-answer") => serve(answer_wrongly),
        _ => serve(check_file),
    }
}

/// Never ends.
fn hang(_path: &Path, _options: Options) -> Result<Report, CheckError> {
    loop {
        thread::park();
    }
}

/// Uses more and more memory until there is none left.
fn fill_memory(_path: &Path, _options: Options) -> Result<Report, CheckError> {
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
fn fill_stack(path: &Path, options: Options) -> Result<Report, CheckError> {
    let block = hint::black_box([1_u8; 1024]);
    let result = fill_stack(path, options);
    hint::black_box(block);
    result
}

/// Panics.
#[expect(clippy::panic, reason = "it is meant to panic")]
fn panic(_path: &Path, _options: Options) -> Result<Report, CheckError> {
    panic!("on purpose")
}

/// Writes something else before the real answer.
fn answer_wrongly(path: &Path, options: Options) -> Result<Report, CheckError> {
    println!("Erika Muster");
    check_file(path, options)
}
