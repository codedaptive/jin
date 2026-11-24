//! `git_ignore_rule_files`: the working copy's `info/exclude` and the ignore-rule files configured outside it.

use super::git_run::git_run;
use super::info_exclude_file::info_exclude_file;
use super::read_dot_git_entry::read_dot_git_entry;
use super::rule_files_in_order::rule_files_in_order;
use super::rule_files_reply::rule_files_reply;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `<git dir>/info/exclude` when `dir` has its own `.git` (read from the filesystem, a linked worktree's pointer
/// followed to its per-worktree folder; returned whether or not the file exists), then
/// `git config --get core.excludesFile` in `dir`, read by `rule_files_reply` with `HOME` for a leading `~`. A failed
/// config call is an Err only when there is no exclude file to return. Same files, in the same order, as
/// the fork's `readGitExcludeExtraPatterns` and `expandUserPath` (4fdda779 src/extraction/index.ts:567-594, :554-558);
/// its `-C <rootDir>` names the folder git already runs in, so it is left out here.
pub(crate) fn git_ignore_rule_files(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let exclude = info_exclude_file(dir, read_dot_git_entry(dir));
    let reply = git_run(dir, &["config", "--get", "core.excludesFile"], policy);
    rule_files_in_order(exclude, rule_files_reply(reply, std::env::var_os("HOME").map(PathBuf::from).as_deref()))
}
