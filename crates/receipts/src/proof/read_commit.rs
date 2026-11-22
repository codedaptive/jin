use std::collections::BTreeSet;
use std::path::Path;

use checks::{Check, CheckFile, Cover};

use super::{commit_receipts, package_paths, CheckRead, CommitRead, CommitReceipt, ProofError};
use crate::check_cover_paths;
use crate::cover::cover_paths;
use crate::entries::{commit_entries, EntriesError};
use crate::git::{list_tree, read_blobs, CommitReader, TreeEntry};
use crate::key::check_key;

/// What commit `rev` holds for its proof (spec s12), from the commit alone: no store, no checkout, nothing written,
/// so every clone gives the same answer. The check files are the commit's `tensile.toml` files at any depth; each
/// sound check's key is taken over the commit's covered entries (its cover paths plus what `pinning` adds for it,
/// less its own results file), and its receipts are the commit's own receipts of that check, each with its bytes
/// and the bytes of the `.minisig` beside it. A package cover is
/// resolved to its paths over the commit's tree (`package_paths`); a package that cannot be resolved is a
/// `ProofError::Package` for the whole read, carrying the check's file, line and column and why, and git failing to
/// read a `Cargo.toml` is `ProofError::Entries`: the read could not finish.
/// `rev` is resolved once; everything after reads that commit.
pub(crate) fn read_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitRead, ProofError> {
    let commit = procio::rev_parse(repo, rev)
        .map_err(|error| EntriesError::Git(error.to_string()))?
        .ok_or_else(|| ProofError::NoSuchCommit(rev.to_owned()))?
        .to_string();
    let listed = list_tree(repo, &commit)?;
    let tree: Vec<TreeEntry> = listed.iter().filter(|entry| entry.mode != "160000").cloned().collect();
    let check_files: Vec<CheckFile> = read_files(repo, &tree, is_check_file)?
        .into_iter()
        .map(|(path, bytes)| CheckFile { path, text: String::from_utf8_lossy(&bytes).into_owned() })
        .collect();
    let blob_paths: BTreeSet<&str> = tree.iter().map(|entry| entry.path.as_str()).collect();
    let checked = checks::read_checks(&check_files, &|path| blob_paths.contains(path));
    let (receipts, refused) = commit_receipts(&read_files(repo, &tree, |path| path.starts_with("validation/tensile/"))?);
    let checks = checked
        .checks
        .iter()
        .map(|check| check_read(repo, &commit, &listed, check, &check_files, &pinning(check), &receipts))
        .collect::<Result<_, _>>()?;
    Ok(CommitRead { commit, has_check_file: !check_files.is_empty(), checks, problems: checked.problems, refused })
}

/// One check's key at `commit`, its definition part taken with a measure's numbers from `check_files` (the commit's
/// check files), and the commit's receipts of it. A package cover is resolved over `listed`, the
/// commit's whole tree with its gitlinks, so the package's paths are the ones the commit holds; a package that
/// cannot be resolved is a `ProofError::Package` carrying the check's file, line and column, and git failing to read
/// a `Cargo.toml` is `ProofError::Entries`. Every other cover gives its paths from the check alone.
fn check_read(
    repo: &Path,
    commit: &str,
    listed: &[TreeEntry],
    check: &Check,
    check_files: &[CheckFile],
    pinning: &[String],
    receipts: &[CommitReceipt],
) -> Result<CheckRead, ProofError> {
    let under = match &check.cover {
        Cover::Package(_) => {
            let package = package_paths(check, &CommitReader { repo, tree: listed })?;
            cover_paths(&package, check, pinning)
        }
        _ => check_cover_paths(check, pinning),
    };
    let entries = commit_entries(repo, commit, under.as_deref())?;
    let key = check_key(&entries, check, check_files)?;
    let receipts = receipts.iter().filter(|read| read.receipt.check.id == check.id).cloned().collect();
    Ok(CheckRead { check: check.clone(), key, receipts })
}

/// The path and bytes of each blob in `tree` whose path `wanted` accepts, sorted by path, read by one `cat-file`.
fn read_files(
    repo: &Path,
    tree: &[TreeEntry],
    wanted: impl Fn(&str) -> bool,
) -> Result<Vec<(String, Vec<u8>)>, EntriesError> {
    let mut chosen: Vec<&TreeEntry> = tree.iter().filter(|entry| wanted(&entry.path)).collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let oids: Vec<String> = chosen.iter().map(|entry| entry.oid.clone()).collect();
    let blobs = read_blobs(repo, &oids)?;
    Ok(chosen.into_iter().map(|entry| entry.path.clone()).zip(blobs).collect())
}

fn is_check_file(path: &str) -> bool {
    path.rsplit('/').next() == Some("tensile.toml")
}
