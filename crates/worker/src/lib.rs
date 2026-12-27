//! Checks each file in a process of its own.
//!
//! Files come from strangers. Rust can't recover when a file makes a check run out of memory or
//! stack, and can't stop a check that never ends. Windows can do all of this for a process.
//!
//! The app starts itself again with [`ARGUMENT`] for each file and sends the path. This worker
//! answers with an [`Outcome`] and ends.

mod child;
mod error;
mod job;
mod message;
mod outcome;
mod workers;

pub use child::serve;
pub use error::WorkerError;
pub use outcome::Outcome;
pub use workers::{Limits, Workers};

/// The argument that makes the app a worker instead of opening its window.
pub const ARGUMENT: &str = "--worker";
