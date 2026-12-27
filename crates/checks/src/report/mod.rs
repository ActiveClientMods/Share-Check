//! What a check found, and what it could not look at.

mod finding;
mod findings;
mod gap;
mod place;
mod secret;

pub use finding::{
    ChangeKind, Concealment, Cover, Direction, Finding, PersonalDataKind, PropertyName, Severity,
};
pub(crate) use findings::MOST_FINDINGS;
pub use findings::{Findings, Report};
pub use gap::Gap;
pub use place::{PageArea, PageSize, Place, RequestPart, TextPart};
pub use secret::{SecretKind, Secrets};
