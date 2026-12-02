//! commit_checks: the checks a commit declares, read from the check files in the commit's tree (spec s12;
//! `ccjin reproduce`, s14, reads them this way).
//! No sibling unit test: it runs git. The ZITs
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims and
//! integration::reproduce_at_verb_tests::reproduce_verb_at_reproduces_where_the_commit_holds_the_receipts_code
//! cover it.
use std::collections::HashSet;
use std::path::Path;

use ccvcslib::{GitVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs};
use checks::{Check, CheckFile};
use receipts::CoverEntry;

use super::is_check_file::is_check_file;
use super::problem_from_checks::problem_from_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;

/// A commit's full id, its covered entries, its check files and their sound checks.
type AtCommit = (String, Vec<CoverEntry>, Vec<CheckFile>, Vec<Check>);

/// `commit` resolved to its full id, the covered entries its tree holds (`receipts::commit_entries` over the whole
/// repository, read once), its check files and their sound checks. The check files are the jin.toml files at any
/// depth in the commit's tree (nested repositories dropped), sorted by path, with the bytes the commit holds; a file
/// a check names is in the repository when the commit's tree holds it. A commit that does not resolve is
/// `CommitUnresolved`, one with no jin.toml `NoCheckFileAt`, and problems in its check files are `Problems`; git
/// failing otherwise broke the read.
pub(super) fn commit_checks(top: &Path, commit: &str) -> Result<AtCommit, SeamError> {
    let vcs = GitVcs::default();
    let oid = vcs
        .resolve_revision(top, commit)
        .map_err(|e| seam_error_from_git(&e))?
        .ok_or_else(|| SeamError::CommitUnresolved(commit.to_string()))?
        .0;
    let tree: Vec<RevisionEntry> = vcs
        .files_at_revision(top, &Revision(oid.clone()))
        .map_err(|e| seam_error_from_git(&e))?
        .into_iter()
        .filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository)
        .collect();
    let mut chosen: Vec<&RevisionEntry> = tree.iter().filter(|entry| is_check_file(&entry.path)).collect();
    chosen.sort_by(|a, b| a.path.cmp(&b.path));
    let ids: Vec<String> = chosen.iter().map(|entry| entry.id.clone()).collect();
    let blobs = vcs.stored_contents(top, &ids).map_err(|e| seam_error_from_git(&e))?;
    let files: Vec<CheckFile> = chosen
        .into_iter()
        .zip(blobs)
        .map(|(entry, bytes)| CheckFile { path: entry.path.clone(), text: String::from_utf8_lossy(&bytes).into_owned() })
        .collect();
    if files.is_empty() {
        return Err(SeamError::NoCheckFileAt(oid));
    }
    let entries = receipts::commit_entries(top, &oid, None)
        .map_err(|e| SeamError::Broke(format!("the code at {oid} cannot be read: {e}")))?;
    let paths: HashSet<&str> = tree.iter().map(|entry| entry.path.as_str()).collect();
    let checked = checks::read_checks(&files, &|path| paths.contains(path));
    if !checked.problems.is_empty() {
        return Err(SeamError::Problems(checked.problems.iter().map(problem_from_checks).collect()));
    }
    Ok((oid, entries, files, checked.checks))
}
