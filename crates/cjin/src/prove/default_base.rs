use cjin_procedure::DefaultBase;
use cjin_repo_git::git_lines;
use std::path::Path;

pub(super) fn default_base(top: &Path) -> Result<(String, Option<DefaultBase>), String> {
    let first = |args: &[&str]| {
        git_lines(top, args).ok()?.into_iter().next().filter(|line| !line.is_empty())
    };
    if let Some(upstream) = first(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]) {
        return first(&["merge-base", "HEAD", "@{upstream}"])
            .map(|commit| (commit, None))
            .ok_or_else(|| format!(
                "3:HEAD's upstream is {upstream}, but git finds no merge-base with it (a shallow clone, or histories that do not meet), \
                 so the change cannot be taken against it. Fix: fetch the history that joins them (git fetch --unshallow), or give \
                 --base <revision>."
            ));
    }
    for branch in ["refs/heads/develop", "refs/remotes/origin/develop"] {
        if let Some(commit) = first(&["merge-base", "HEAD", branch]) {
            return Ok((commit.clone(), Some(DefaultBase::ForkPoint(commit))));
        }
    }
    Ok(("HEAD".into(), Some(DefaultBase::Head)))
}
