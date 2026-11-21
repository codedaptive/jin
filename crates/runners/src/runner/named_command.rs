//! `NamedCommand`: the runner's command for a named set of tests.
//!
//! No sibling unit tests: a type alias holds no logic.

/// The check's `run` words narrowed to the named tests; `None` when they cannot be narrowed.
pub(crate) type NamedCommand = fn(run: &[String], names: &[String]) -> Option<Vec<String>>;
