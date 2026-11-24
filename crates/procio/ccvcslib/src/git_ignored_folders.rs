//! `git_ignored_folders`: the entries git ignores under a folder, a wholly ignored folder as one entry.

use super::git_run::git_run;
use super::listed_entries::listed_entries;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git ls-files -z -o -i --exclude-standard --directory` in `dir`, read by `listed_entries`: a folder ignored
/// as a whole is one entry ending in `/`; a folder holding only ignored files is listed as `sub/` and again with its
/// files (`sub/y.log`); entries are relative to `dir`. Same command and output handling as the fork's `listIgnoredDirs`
/// and `listGitIgnoredDirectories` (4fdda779 src/extraction/index.ts:870-881, :605-630).
pub(crate) fn git_ignored_folders(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let args = ["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"];
    reply_text(git_run(dir, &args, policy)).map(|text| listed_entries(&text))
}
