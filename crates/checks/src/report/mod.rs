//! What a check found, and what it could not look at.

mod finding;
mod findings;
mod gap;
mod place;

pub use finding::{Cover, Finding, Severity};
pub use findings::{Findings, Report};
pub use gap::Gap;
pub use place::{PageArea, PageSize, Place};
