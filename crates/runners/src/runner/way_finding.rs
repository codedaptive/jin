//! `WayFinding`: the files a runner's tool reads only to find its way (spec s8, a learning run).
//!
//! No sibling unit tests: a type alias holds no logic.

/// The repository-relative paths, with `/`, that the runner's tool reads only to find its way, not as inputs of the
/// tests, for `check` in the repository `reader` reads; a learning run does not report them. An error is the
/// message of a read or a manifest that could not be worked out.
pub(crate) type WayFinding = fn(&checks::Check, &dyn checks::RepoReader) -> Result<Vec<String>, String>;
