//! `NamedCommand`: the runner's command for a named set of tests.
//!
//! No sibling unit tests: a type alias holds no logic.

/// The check's `run` words narrowed to the named tests; `None` when they cannot be narrowed, which includes a run that
/// does not start the runner's tool (`make test`, `env make go test`, `python script.py pytest`).
pub(crate) type NamedCommand = fn(run: &[String], names: &[String]) -> Option<Vec<String>>;
