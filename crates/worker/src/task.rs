//! What a worker is asked to do.

use std::ffi::OsString;

/// The argument that makes the app a worker instead of opening its window.
const WORKER: &str = "--worker";

/// The argument in front of the number of a page.
const PAGE: &str = "--page";

/// What a worker does with its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    /// It checks the file.
    Check,
    /// It draws the page with this number.
    DrawPage(u32),
}

impl Task {
    /// Returns the arguments that start a worker with this task.
    pub(crate) fn arguments(self) -> Vec<String> {
        let mut arguments = vec![WORKER.to_owned()];
        if let Self::DrawPage(number) = self {
            arguments.extend([PAGE.to_owned(), number.to_string()]);
        }
        arguments
    }

    /// Returns the task in the arguments of this start, without the program itself. There is none when the
    /// app was started by a person.
    pub fn from_arguments(arguments: impl IntoIterator<Item = OsString>) -> Option<Self> {
        let mut arguments = arguments.into_iter();
        if arguments.next()? != WORKER {
            return None;
        }
        let Some(kind) = arguments.next() else {
            return Some(Self::Check);
        };
        let number = arguments.next()?;
        (kind == PAGE).then_some(Self::DrawPage(number.to_str()?.parse().ok()?))
    }
}

#[cfg(test)]
mod tests {
    //! Tests that a worker does what it was asked for.

    use super::*;

    /// Both tasks.
    mod given_a_task {
        use super::*;

        #[test]
        fn when_it_is_sent_as_arguments_then_the_same_arrives() {
            for task in [Task::Check, Task::DrawPage(12)] {
                let arguments = task.arguments().into_iter().map(OsString::from);

                assert_eq!(Task::from_arguments(arguments), Some(task));
            }
        }
    }

    /// Arguments of a normal start.
    mod given_a_start_by_a_person {
        use super::*;

        #[test]
        fn when_it_names_files_or_nothing_then_there_is_no_task() {
            assert_eq!(Task::from_arguments([]), None);
            assert_eq!(Task::from_arguments([OsString::from("offer.pdf")]), None);
        }
    }
}
