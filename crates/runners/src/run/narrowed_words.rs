//! `narrowed_words`: the check's `run` words narrowed to a named set of tests, when its runner can build that set.
//!
//! No sibling unit tests: proved through narrows_tests and run_command_tests, its two callers' tests.

use checks::Check;

use super::reader_for::reader_for;

/// `check.run` narrowed to `names` by its runner's named-set command (`named_command`); `None` when the check has no
/// reader, its runner has no named-set command, or that command cannot build this set (no names, or a run that does
/// not start the runner's tool).
pub(crate) fn narrowed_words(check: &Check, names: &[String]) -> Option<Vec<String>> {
    let named = reader_for(check).ok()?.runner()?.named_command?;
    named(&check.run, names)
}
