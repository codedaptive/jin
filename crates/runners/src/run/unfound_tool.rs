//! `unfound_tool`: the outcome of a run whose tool was not found before it started.

use std::path::Path;

use receipts::Outcome;

use super::broken::broken;
use super::in_repository_but::in_repository_but;
use super::inside_repo::inside_repo;
use super::not_available::not_available;

/// The outcome for `tool`, which was not found as a program the run can start. A tool in the repository (`inside_repo`
/// from `cwd`, with `roots`) is the repository's own fault, not the machine's, so the run is `broken` (spec s9) with
/// no exit code: `<tool> is in the repository but missing` when `exists` says there is nothing at `cwd` joined with
/// `tool`, else `<tool> is in the repository but cannot be executed`. Any other tool is `not available`, naming it
/// (spec s7, s9: a machine lacking an installed tool).
pub(crate) fn unfound_tool(tool: String, roots: &[&Path], cwd: &Path, exists: impl Fn(&Path) -> bool) -> Outcome {
    if !inside_repo(&tool, cwd, roots) {
        return not_available(tool);
    }
    let lack = if exists(&cwd.join(&tool)) { "cannot be executed" } else { "missing" };
    broken(in_repository_but(&tool, lack), None)
}
