//! Reads each file in a process of its own.
//!
//! Files come from strangers. Rust can't recover when a file makes a check run out of memory or
//! stack, and can't stop a check that never ends. Windows can do all of this for a process.
//!
//! The app starts itself again with a [`Task`] for each file and sends the path. This worker checks
//! the file or draws one of its pages, answers and ends.

mod answer;
mod child;
mod error;
mod job;
mod message;
mod outcome;
mod picture;
mod task;
mod workers;

pub use child::serve;
pub use error::WorkerError;
pub use outcome::Outcome;
pub use task::Task;
pub use workers::{Limits, Workers};
