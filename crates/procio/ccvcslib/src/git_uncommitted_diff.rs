//! `git_uncommitted_diff`: the exact bytes of a repository's tracked diff against its checked-out revision.
//!
//! No sibling unit tests: it runs git, which a unit test may not, and has no parse of its own; it is proved by the
//! integration test in `tests/vcs/git_vcs_runner_reads.rs`.

use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run::git_run;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError, VcsFailure};
use std::path::Path;

/// The tracked diff's flags, the base it diffs against left off: its quoting, file modes, colour, external drivers,
/// text conversion, rename detection, path prefixes and hunk shape (algorithm, context, indent heuristic, blank
/// context lines) pinned, so neither the repository's nor the user's git configuration changes them.
/// `core.fileMode=true` makes a chmod show even where the repository's own configuration turned file modes off;
/// `--binary` writes binary changes as applicable patches, with full object names on those files only (a text
/// file's `index` line keeps abbreviated ones). They are the flags Tensile's runners pin on the diff of a
/// repository's changes.
const DIFF: [&str; 18] = [
    "-c",
    "core.quotepath=off",
    "-c",
    "core.fileMode=true",
    "-c",
    "diff.suppressBlankEmpty=false",
    "diff",
    "--binary",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--diff-algorithm=myers",
    "--unified=3",
    "--inter-hunk-context=0",
    "--no-indent-heuristic",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// `git diff` with the `DIFF` flags in `dir` against its base, stdout exactly as git wrote it (empty when clean).
/// The base is the checked-out revision (`rev-parse -q --verify HEAD^{commit}`); when that exits 1 (`-q` prints
/// nothing: HEAD is unborn) it is the empty tree, asked of git (`hash-object -t tree --stdin` given no input, so it
/// is right for SHA-1 and SHA-256 repositories alike and needs no `/dev/null`). Any other rev-parse failure is
/// Failed with git's words and its exit status carried, "not a git repository" included: a folder that is no
/// repository must not pass for one with no commit and be diffed against the empty tree. At most three git calls,
/// each bounded. Answers what Tensile's runners ask git for a repository's tracked changes against its base
/// revision.
pub(crate) fn git_uncommitted_diff(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    let base = match git_run(dir, &["rev-parse", "-q", "--verify", "HEAD^{commit}"], policy) {
        GitReply::Ok(stdout) => String::from_utf8_lossy(&stdout).trim().to_string(),
        GitReply::Exit { status: Some(1), .. } => {
            let tree = ["hash-object", "-t", "tree", "--stdin"];
            reply_text(git_run_with_input(dir, &tree, policy, Some(&[]), GitLimit::Bounded))?.trim().to_string()
        }
        GitReply::Exit { status, stderr } => {
            return Err(VcsError::Failed(VcsFailure { message: stderr.trim().to_string(), exit_status: status }))
        }
        unavailable @ GitReply::Unavailable => return Err(reply_error(unavailable)),
    };
    reply_bytes(git_run(dir, &[&DIFF[..], &[base.as_str()]].concat(), policy))
}
