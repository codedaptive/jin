//! `git_untracked_folders`: the untracked, not-ignored entries under a folder, collapsed.

use super::git_run::git_run;
use super::listed_entries::listed_entries;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git ls-files -z -o --exclude-standard --directory` in `dir`, read by `listed_entries`: a wholly untracked
/// folder is one entry ending in `/`, relative to `dir`. Same command and output handling as
/// the fork's `discoverEmbeddedRepoRoots` (4fdda779 src/extraction/index.ts:1179-1190).
pub(crate) fn git_untracked_folders(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let args = ["ls-files", "-z", "-o", "--exclude-standard", "--directory"];
    reply_text(git_run(dir, &args, policy)).map(|text| listed_entries(&text))
}
