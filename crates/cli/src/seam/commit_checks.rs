//! commit_checks: the checks a commit declares, read from the check files in the commit's tree (spec s12;
//! `ccjin reproduce`, s14, reads them this way).
//! No sibling unit test: it runs git. The ZITs
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims and
//! integration::reproduce_at_verb_tests::reproduce_verb_at_reproduces_where_the_commit_holds_the_receipts_code
//! cover it.
use std::collections::HashSet;
use std::path::Path;

use ccvcslib::RevisionEntryKind;
use checks::{Check, CheckFile};
use receipts::{CommitFiles, CommitFilesError, CoverEntry};

use super::problem_from_checks::problem_from_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;

/// A commit's full id, its covered entries, its check files and their sound checks.
type AtCommit = (String, Vec<CoverEntry>, Vec<CheckFile>, Vec<Check>);

/// `commit` resolved to its full id, the covered entries its tree holds (`receipts::commit_entries` over the whole
/// repository, read once), its check files and their sound checks. The check files are read by
/// `receipts::commit_check_files`; a file a check names is in the repository when the commit's tree holds it outside
/// a nested repository. A commit that does not resolve is `CommitUnresolved`, one with no jin.toml `NoCheckFileAt`,
/// and problems in its check files are `Problems`; git failing otherwise broke the read.
pub(super) fn commit_checks(top: &Path, commit: &str) -> Result<AtCommit, SeamError> {
    let CommitFiles { commit: oid, listed, check_files } =
        receipts::commit_check_files(top, commit).map_err(|e| match e {
            CommitFilesError::NoSuchCommit(_) => SeamError::CommitUnresolved(commit.to_string()),
            CommitFilesError::Git(e) => seam_error_from_git(&e),
        })?;
    if check_files.is_empty() {
        return Err(SeamError::NoCheckFileAt(oid));
    }
    let entries = receipts::commit_entries(top, &oid, None)
        .map_err(|e| SeamError::Broke(format!("the code at {oid} cannot be read: {e}")))?;
    let paths: HashSet<&str> = listed
        .iter()
        .filter(|entry| entry.kind() != RevisionEntryKind::NestedRepository)
        .map(|entry| entry.path.as_str())
        .collect();
    let checked = checks::read_checks(&check_files, &|path| paths.contains(path));
    if !checked.problems.is_empty() {
        return Err(SeamError::Problems(checked.problems.iter().map(problem_from_checks).collect()));
    }
    Ok((oid, entries, check_files, checked.checks))
}
