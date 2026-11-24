//! `git_nested_repository_pins`: every nested repository the index records, with the revision it pins.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_nested_pins`) has its own; it is
//! proved by the integration test in `tests/vcs/git_vcs_runner_reads.rs`.

use super::git_run::git_run;
use super::parse_nested_pins::parse_nested_pins;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, NestedPin, VcsError};
use std::path::Path;

/// `git ls-files -z -s --full-name -- :/` in `dir`, read by `parse_nested_pins`. `-z` keeps each path's bytes with
/// no quoting; `-s` gives each entry's mode, object and stage; `--full-name` and the `:/` pathspec (top magic) cover
/// the whole working copy from any folder of it, paths from its top. Both policies remove an inherited
/// `GIT_LITERAL_PATHSPECS`, which would make git read `:/` as a file name. Answers what Tensile's
/// runners ask git for an index's nested repositories (their `list_gitlinks`).
pub(crate) fn git_nested_repository_pins(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
    let args = ["ls-files", "-z", "-s", "--full-name", "--", ":/"];
    parse_nested_pins(&reply_bytes(git_run(dir, &args, policy))?)
}
