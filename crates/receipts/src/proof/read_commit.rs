use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use ccvcslib::{RevisionEntry, RevisionEntryKind};
use checks::{Check, CheckIndex};

use super::{
    check_under, commit_check_files, commit_receipts, CheckRead, CommitFiles, CommitRead, CommitReader,
    CommitReceipt, ProofError,
};
use crate::cover::{entry_digest, CoverEntry};
use crate::entries::{is_under, stored_blobs, tree_ids};
use crate::key::check_key_with;
use crate::lookup::replaced_ids;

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
