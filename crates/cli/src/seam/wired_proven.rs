//! wired_proven: what `tn proven` answers through the checks, receipts and runners crates (spec s12).
use super::check_base::check_base;
use super::declared_checks::declared_checks;
use super::problem_from_checks::problem_from_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::proof::check_status;
use crate::report::CheckReport;
use procio::GitError;
use receipts::{Receipt, RunScope, StoredReceipt};
use std::path::Path;

/// Every check's proof at `args.commit`, from that commit's own receipts, answered only when the commit is HEAD
/// and the folder is clean. In a clean folder at HEAD the tracked files are the commit's own and there are no
/// untracked files git does not ignore, so the check files, the covered code and the receipts in
/// validation/tensile/ on disk are the commit's own, and reading them answers for the commit (spec s12). Any
/// other commit, or HEAD with changes or untracked files, is "not built": receipts publishes no read of a
/// commit's tree. No store is opened; with `args.sealed`, only sealed receipts count.
pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let asked = match procio::rev_parse(&top, &args.commit) {
        Ok(Some(oid)) => oid,
        Ok(None) | Err(GitError::Exit { .. }) => return Err(SeamError::CommitUnresolved(args.commit.clone())),
        Err(e) => return Err(seam_error_from_git(&e)),
    };
    let head = procio::rev_parse(&top, "HEAD").map_err(|e| seam_error_from_git(&e))?;
    let changed = procio::changed_files(&top, "HEAD").map_err(|e| seam_error_from_git(&e))?;
    let untracked = procio::untracked_files(&top).map_err(|e| seam_error_from_git(&e))?;
    if head != Some(asked) || !changed.is_empty() || !untracked.is_empty() {
        return Err(SeamError::NotBuilt { lane: "receipts", api: "read proof at a commit from its own receipts" });
    }
    let d = declared_checks(&top)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let listing = receipts::read_directory(&d.top);
    Ok(d.checked
        .checks
        .iter()
        .map(|c| {
            let covered = runners::cover::read_covered_code(c, &d.top);
            let found = candidates(&listing.receipts, &c.id, args.sealed);
            check_status(c, check_base(c), covered.as_ref().map_err(String::as_str), &found)
        })
        .collect())
}

/// The receipts of `check_id` in the directory, each as the store would hold a whole run's shared receipt; with
/// `sealed`, only the sealed ones.
fn candidates(receipts: &[Receipt], check_id: &str, sealed: bool) -> Vec<StoredReceipt> {
    receipts
        .iter()
        .filter(|r| r.check.id == check_id && (!sealed || r.code.sealed))
        .map(|r| StoredReceipt { receipt: r.clone(), scope: RunScope::Whole, in_directory: true })
        .collect()
}
