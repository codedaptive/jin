use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use ccvcslib::{RevisionEntry, RevisionEntryKind};
use checks::{Check, CheckIndex, Cover};

use super::{
    commit_check_files, commit_receipts, package_paths, CheckRead, CommitFiles, CommitRead, CommitReader,
    CommitReceipt, ProofError,
};
use crate::check_cover_paths;
use crate::cover::{cover_paths, entry_digest, CoverEntry};
use crate::entries::{is_under, stored_blobs, tree_ids};
use crate::key::check_key_with;
use crate::lookup::replaced_ids;

/// What commit `rev` holds for its proof (spec s12), from the commit alone: no store, no checkout, nothing written,
/// so every clone gives the same answer. The check files are the commit's `jin.toml` files at any depth, read with
/// its tree by `commit_check_files`, and one `CheckIndex` over them serves the checks read and every check's measure
/// numbers, so each file is parsed once; each sound check's key is taken over the commit's covered entries (its cover
/// paths plus what `pinning` adds for it, less its own results file), and its receipts are the commit's own receipts
/// of that check, each kept with its blob id, less those a newer one of the same key and platform names in its
/// `replaces` (`replaced_ids`, spec s7; every commit receipt is in the commit's directory). A package cover is
/// resolved to its paths over the commit's tree (`package_paths`); a package that cannot be resolved is a
/// `ProofError::Package` for the whole read, carrying the check's file, line and column and why, and git failing to
/// read a `Cargo.toml` is `ProofError::Entries`: the read could not finish. The receipts are read first, then every
/// check's paths are worked out, then the covered entries, so a package error comes before a failed read of a
/// covered link's blob.
/// `rev` is resolved once; everything after reads that commit. The tree is listed once. The receipt files are read in
/// batches (`commit_receipts`), each parsed and its bytes dropped; a receipt blob git cannot read is refused
/// (`ReceiptFileError::Io`, by its path) and the read goes on. One `CommitReader` serves every package cover and
/// asks git for each manifest once. The covered entries are built from the tree's blob ids with no bytes, and only
/// the covered links' blobs are read, in bounded batches (`tree_ids`). Each covered path's digest is computed once,
/// the first time a check needs it; each check keys the entries under its paths by borrowing them, in path order, as
/// `commit_entries` would give them.
pub(crate) fn read_commit(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
) -> Result<CommitRead, ProofError> {
    let CommitFiles { commit, listed, check_files } = commit_check_files(repo, rev)?;
    let tree: Vec<RevisionEntry> =
        listed.iter().filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository).cloned().collect();
    let blob_paths: BTreeSet<&str> = tree.iter().map(|entry| entry.path.as_str()).collect();
    let index = CheckIndex::new(&check_files);
    let checked = index.checks(&|path| blob_paths.contains(path));
    let read = stored_blobs(repo);
    let (receipts, refused) = commit_receipts(&tree, &read);
    let reader = CommitReader::with_tree(repo, listed);
    let unders: Vec<Option<Vec<String>>> =
        checked.checks.iter().map(|check| check_under(&reader, check, &pinning(check))).collect::<Result<_, _>>()?;
    let wanted = |path: &str| unders.iter().any(|under| is_under(path, under.as_deref()));
    let entries = tree_ids(reader.tree(), wanted, &read)?;
    let digests: RefCell<HashMap<&str, String>> = RefCell::default();
    let checks = checked
        .checks
        .iter()
        .zip(&unders)
        .map(|(check, under)| {
            let digest = |entry| digest_once(&digests, entry);
            check_read(&entries, under.as_deref(), check, &index, &digest, &receipts)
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
/// part taken with a measure's numbers from `index` (over the commit's check files), and the commit's receipts of it
/// that no newer one of theirs replaces (`replaced_ids`).
fn check_read<'a>(
    entries: &'a [CoverEntry],
    under: Option<&[String]>,
    check: &Check,
    index: &CheckIndex<'_>,
    digest: &dyn Fn(&'a CoverEntry) -> String,
    receipts: &[CommitReceipt],
) -> Result<CheckRead, ProofError> {
    let covered: Vec<&'a CoverEntry> = entries.iter().filter(|entry| is_under(&entry.path, under)).collect();
    let key = check_key_with(&covered, check, index, digest)?;
    let of_check: Vec<&CommitReceipt> = receipts.iter().filter(|read| read.receipt.check.id == check.id).collect();
    let replaced = replaced_ids(of_check.iter().map(|read| (&read.receipt, true, read.replaces.as_slice())));
    let receipts = of_check.into_iter().filter(|read| !replaced.contains(&read.receipt.id)).cloned().collect();
    Ok(CheckRead { check: check.clone(), key, receipts })
}

/// `entry`'s digest from `digests`, computed with `entry_digest` and kept there the first time its path is asked for.
fn digest_once<'a>(digests: &RefCell<HashMap<&'a str, String>>, entry: &'a CoverEntry) -> String {
    digests.borrow_mut().entry(entry.path.as_str()).or_insert_with(|| entry_digest(entry)).clone()
}
