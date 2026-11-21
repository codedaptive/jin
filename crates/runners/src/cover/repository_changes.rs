//! `repository_changes`: a repository's changes not yet committed, untracked paths included.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use super::git_stdout::git_stdout;
use super::parse_listing::parse_listing;
use super::read_untracked::read_untracked;
use super::uncommitted_bytes::uncommitted_bytes;

/// The tracked diff's flags, the base it diffs against left off: its quoting, file modes, colour, external
/// drivers, text conversion, rename detection, path prefixes and hunk shape (algorithm, context, indent heuristic,
/// blank context lines) pinned, so neither the repository's nor the user's git configuration changes them.
/// `core.fileMode=true` makes a chmod show even where the repository's own configuration turned file modes off.
/// `--binary` gives full object names, so `core.abbrev` cannot change them either.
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

/// The changes not yet committed in the repository checked out at `dir`: the tracked diff (staged or not) against
/// HEAD when `has_commit`, else against the empty tree, so a file staged in a repository with no commit counts by
/// its content on disk; then each untracked, non-ignored path read from disk by `read_untracked`, laid out by
/// `uncommitted_bytes`; empty when it is clean. A nested repository among the untracked paths is read by this
/// function again; links are not followed, so the recursion ends with the folder tree.
pub(crate) fn repository_changes(dir: &Path, has_commit: bool) -> Result<Vec<u8>, String> {
    let base = if has_commit { "HEAD".to_owned() } else { empty_tree(dir)? };
    let diff = git_stdout(dir, &[&DIFF[..], &[base.as_str()]].concat())?;
    let listed = parse_listing(&git_stdout(dir, &["ls-files", "-z", "--others", "--exclude-standard"])?)?;
    let mut untracked = Vec::new();
    for path in &listed {
        untracked.extend(read_untracked(dir, path)?);
    }
    Ok(uncommitted_bytes(&diff, &untracked))
}

/// The id of the empty tree in the repository at `dir`, asked of git so it is right for SHA-1 and SHA-256
/// repositories alike.
fn empty_tree(dir: &Path) -> Result<String, String> {
    let stdout = git_stdout(dir, &["hash-object", "-t", "tree", "/dev/null"])?;
    Ok(String::from_utf8_lossy(&stdout).trim().to_owned())
}
