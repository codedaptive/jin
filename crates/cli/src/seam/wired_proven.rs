//! wired_proven: what `tn proven` answers through the receipts crate's proof at a commit (spec s12).
use super::problem_from_checks::problem_from_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::proof::{pinning_for, problem_from_refused, proof_report};
use crate::report::{CheckReport, Problem};
use receipts::ProofError;
use std::path::Path;

/// Every check's proof at `args.commit`, from that commit alone: its check files, its covered code and its own
/// receipts under validation/tensile/, read from git. No store is opened, nothing is checked out and nothing in the
/// working folder is read, so any commit answers, and every clone gives the same answer. With `args.sealed`, only
/// sealed receipts count. The commit's check-file problems, a package cover that cannot be resolved (as a check-file
/// problem naming its fix) and the files under validation/tensile/ that are not receipts are answered as problems; a
/// commit with no tensile.toml has nothing to prove.
pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let proof = receipts::proof_at_commit(&top, &args.commit, &pinning_for).map_err(|e| match e {
        ProofError::NoSuchCommit(rev) => SeamError::CommitUnresolved(rev),
        ProofError::Package(why) => SeamError::Problems(vec![problem_from_package(&why)]),
        other => SeamError::Broke(other.to_string()),
    })?;
    if !proof.problems.is_empty() || !proof.refused.is_empty() {
        let refused = proof.refused.iter().map(|error| problem_from_refused(&top, error));
        return Err(SeamError::Problems(
            proof.problems.iter().map(problem_from_checks).chain(refused.map(|p| problem_from_checks(&p))).collect(),
        ));
    }
    if !proof.has_check_file {
        return Err(SeamError::NoCheckFileAt(proof.commit));
    }
    Ok(proof.checks.iter().map(|check| proof_report(check, args.sealed)).collect())
}

/// A package cover that cannot be resolved, as a problem at tensile.toml:1:1: `ProofError::Package` names neither the
/// check nor its file, so the top of the root check file is the nearest place it can point to. Every
/// `checks::package_cover` error a proof can reach ends ": <fix>", so the part after the last ": " is the fix.
fn problem_from_package(why: &str) -> Problem {
    let (cause, fix) = why.rsplit_once(": ").unwrap_or((why, "use a path cover"));
    Problem {
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        what: format!("cannot resolve a check's package cover: {cause}"),
        fix: fix.into(),
    }
}
