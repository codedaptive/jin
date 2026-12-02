use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use ccvcslib::{GitVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs};
use checks::{Check, CheckFile, Cover};

use super::{commit_receipts, package_paths, CheckRead, CommitRead, CommitReader, CommitReceipt, ProofError};
use crate::check_cover_paths;
use crate::cover::{cover_paths, entry_digest, CoverEntry};
use crate::entries::{is_under, tree_entries, EntriesError};
use crate::key::check_key_with;

/// What commit `rev` holds for its proof (spec s12), from the commit alone: no store, no checkout, nothing written,
/// so every clone gives the same answer. The check files are the commit's `jin.toml` files at any depth; each
/// sound check's key is taken over the commit's covered entries (its cover paths plus what `pinning` adds for it,
/// less its own results file), and its receipts are the commit's own receipts of that check, each with its bytes.
/// A package cover is
/// resolved to its paths over the commit's tree (`package_paths`); a package that cannot be resolved is a
/// `ProofError::Package` for the whole read, carrying the check's file, line and column and why, and git failing to
/// read a `Cargo.toml` is `ProofError::Entries`: the read could not finish. Every check's paths are worked out before
/// any covered blob is read, so a package error comes before a failed blob read.
/// `rev` is resolved once; everything after reads that commit. The tree is listed once, and git is asked for each
/// covered blob and each package manifest at most once per commit, whatever the number of checks: one `CommitReader`
/// serves every package cover and keeps what it reads, and the covered blobs are then read together, those it already
/// holds reused. A blob that is both a check file or receipt and covered is asked by both reads. Each covered path's
/// digest is computed once, the first time a check needs it; each check keys the entries under its paths by borrowing
/// them, in path order, as `commit_entries` would give them.
pub(crate) fn read_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitRead, ProofError> {
    let vcs = GitVcs::default();
    let Revision(commit) = vcs
        .resolve_revision(repo, rev)
        .map_err(EntriesError::from)?
        .ok_or_else(|| ProofError::NoSuchCommit(rev.to_owned()))?;
    let listed = vcs.files_at_revision(repo, &Revision(commit.clone())).map_err(EntriesError::from)?;
    let tree: Vec<RevisionEntry> =
        listed.iter().filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository).cloned().collect();
    let check_files: Vec<CheckFile> = read_files(repo, &tree, is_check_file)?
        .into_iter()
        .map(|(path, bytes)| CheckFile { path, text: String::from_utf8_lossy(&bytes).into_owned() })
        .collect();
    let blob_paths: BTreeSet<&str> = tree.iter().map(|entry| entry.path.as_str()).collect();
    let checked = checks::read_checks(&check_files, &|path| blob_paths.contains(path));
    let (receipts, refused) = commit_receipts(&read_files(repo, &tree, |path| path.starts_with("validation/jin/"))?);
    let reader = CommitReader { repo, tree: &listed, read: RefCell::default() };
    let unders: Vec<Option<Vec<String>>> =
        checked.checks.iter().map(|check| check_under(&reader, check, &pinning(check))).collect::<Result<_, _>>()?;
    let wanted = |path: &str| unders.iter().any(|under| is_under(path, under.as_deref()));
    let entries = tree_entries(repo, &listed, wanted, reader.read.into_inner())?;
    let digests: RefCell<HashMap<&str, String>> = RefCell::default();
    let checks = checked
        .checks
        .iter()
        .zip(&unders)
        .map(|(check, under)| {
            let digest = |entry| digest_once(&digests, entry);
            check_read(&entries, under.as_deref(), check, &check_files, &digest, &receipts)
        })
        .collect::<Result<_, _>>()?;
    Ok(CommitRead { commit, has_check_file: !check_files.is_empty(), checks, problems: checked.problems, refused })
}

/// The paths `check`'s entries are listed under, `None` for the whole repository, with what `pinning` adds. A package
/// cover is resolved through `reader`, over the commit's whole tree with its gitlinks, so the package's paths are the
/// ones the commit holds; a package that cannot be resolved is a `ProofError::Package` carrying the check's file, line and
/// column, and git failing to read a `Cargo.toml` is `ProofError::Entries`. Every other cover gives its paths from the
/// check alone.
fn check_under(reader: &CommitReader, check: &Check, pinning: &[String]) -> Result<Option<Vec<String>>, ProofError> {
    Ok(match &check.cover {
        Cover::Package(_) => cover_paths(&package_paths(check, reader)?, check, pinning),
        _ => check_cover_paths(check, pinning),
    })
}

/// One check's key over the commit's `entries` under its paths `under`, each digest from `digest`, its definition
/// part taken with a measure's numbers from `check_files` (the commit's check files), and the commit's receipts of it.
fn check_read<'a>(
    entries: &'a [CoverEntry],
    under: Option<&[String]>,
    check: &Check,
    check_files: &[CheckFile],
    digest: &dyn Fn(&'a CoverEntry) -> String,
    receipts: &[CommitReceipt],
) -> Result<CheckRead, ProofError> {
    let covered: Vec<&'a CoverEntry> = entries.iter().filter(|entry| is_under(&entry.path, under)).collect();
    let key = check_key_with(&covered, check, check_files, digest)?;
    let receipts = receipts.iter().filter(|read| read.receipt.check.id == check.id).cloned().collect();
    Ok(CheckRead { check: check.clone(), key, receipts })
}

/// `entry`'s digest from `digests`, computed with `entry_digest` and kept there the first time its path is asked for.
fn digest_once<'a>(digests: &RefCell<HashMap<&'a str, String>>, entry: &'a CoverEntry) -> String {
    digests.borrow_mut().entry(entry.path.as_str()).or_insert_with(|| entry_digest(entry)).clone()
}

/// The path and bytes of each blob in `tree` whose path `wanted` accepts, sorted by path, read by one
/// `stored_contents` question.
fn read_files(
    repo: &Path,
    tree: &[RevisionEntry],
    wanted: impl Fn(&str) -> bool,
) -> Result<Vec<(String, Vec<u8>)>, EntriesError> {
    let mut chosen: Vec<&RevisionEntry> = tree.iter().filter(|entry| wanted(&entry.path)).collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let ids: Vec<String> = chosen.iter().map(|entry| entry.id.clone()).collect();
    let blobs = GitVcs::default().stored_contents(repo, &ids)?;
    Ok(chosen.into_iter().map(|entry| entry.path.clone()).zip(blobs).collect())
}

fn is_check_file(path: &str) -> bool {
    path.rsplit('/').next() == Some("jin.toml")
}
