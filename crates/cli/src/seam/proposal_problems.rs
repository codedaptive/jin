//! proposal_problems: whether a proposed top tensile.toml reads cleanly beside the repository's check files.
use checks::{CheckFile, Problem};

/// The ids of the checks a proposed top `tensile.toml` of `text` declares, in order, read beside the `existing`
/// check files (`in_repo` as `checks::read_checks` takes it), or the problems it brings. The proposal's problems are
/// those the reading of `existing` plus the proposal has and the reading of `existing` alone does not, so a problem an
/// existing file already has does not block it. The proposal is read after `existing`, so an id it shares with an
/// existing check is a problem at the proposal's place. The rule sits in the seam because it is `tn init`'s rule for
/// what stops it writing (only the problems the proposal brings), not a rule for reading check files.
pub(crate) fn proposal_problems(
    existing: &[CheckFile],
    text: &str,
    in_repo: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, Vec<Problem>> {
    let before = checks::read_checks(existing, in_repo).problems;
    let mut files = existing.to_vec();
    files.push(CheckFile { path: "tensile.toml".to_string(), text: text.to_string() });
    let after = checks::read_checks(&files, in_repo);
    let brought: Vec<Problem> = after.problems.into_iter().filter(|p| !before.contains(p)).collect();
    if !brought.is_empty() {
        return Err(brought);
    }
    Ok(after.checks.into_iter().filter(|c| c.file == "tensile.toml").map(|c| c.id).collect())
}
