use super::narrowed_proof::narrowed_proof;
use super::not_receipt_report::not_receipt_report;
use super::not_receipts_of::not_receipts_of;
use super::problem_from_checks::problem_from_checks;
use super::proven_refusals::proven_refusals;
use super::seam_error_from_git::seam_error_from_git;
use super::store_mode::store_mode;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::proof::{problem_from_refused, proof_report};
use crate::report::{CheckReport, Problem};
use ccvcslib::{GitVcs, Vcs};
use receipts::{CommitFilesError, Dispute, LocalProof, PackageProblem, ProofError};
use std::path::Path;

pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let files = receipts::commit_check_files(&top, &args.commit).map_err(|e| match e {
        CommitFilesError::NoSuchCommit(rev) => SeamError::CommitUnresolved(rev),
        CommitFilesError::Git(e) => seam_error_from_git(&e),
    })?;
    let index = checks::CheckIndex::new(&files.check_files);
    let store_stands = crate::proof::store_stands(&index);
    let store = (store_stands && top.join(".jin").is_dir())
        .then(|| receipts::open_store_mode(&top, store_mode(&index, &[])))
        .transpose()
        .map_err(|e| SeamError::Broke(e.to_string()))?;
    let (LocalProof { proof, standings, local }, narrowings) =
        narrowed_proof(&top, &files.commit, args, store.as_ref()).map_err(|e| match e {
        ProofError::NoSuchCommit(rev) => SeamError::CommitUnresolved(rev),
        ProofError::Package(problem) => SeamError::Problems(vec![problem_from_package(&problem)]),
        other => SeamError::Broke(other.to_string()),
    })?;
    if let Some(e) = proven_refusals(&top, proof.problems.iter().map(problem_from_checks).collect(), &proof.refused) {
        return Err(e);
    }
    if !proof.has_check_file {
        return Err(SeamError::NoCheckFileAt(proof.commit));
    }
    let disputed = |dispute: &Dispute| receipts::disputed_tests_at_commit(&top, &proof.commit, dispute);
    Ok(proof
        .checks
        .iter()
        .zip(&standings)
        .zip(&narrowings)
        .zip(local)
        .map(|(((check, standing), narrowing), local_proof)| {
            let report = proof_report(check, standing, narrowing, args.sealed, &disputed, store_stands);
            let not_receipts = not_receipts_of(&proof.refused, &check.check);
            if not_receipts.is_empty() {
                return CheckReport { local_proof, ..report };
            }
            let problems: Vec<_> = not_receipts.into_iter().map(|e| problem_from_refused(&top, e)).collect();
            let CheckReport { id, kind, level, here, .. } = report;
            not_receipt_report(CheckReport { id, kind, level, here, local_proof, ..CheckReport::default() }, &problems)
        })
        .collect())
}

fn problem_from_package(problem: &PackageProblem) -> Problem {
    let (cause, fix) = problem.why.rsplit_once(": ").unwrap_or((&problem.why, "use a path cover"));
    Problem {
        file: problem.file.clone(),
        line: u32::try_from(problem.line).unwrap_or(u32::MAX),
        col: u32::try_from(problem.col).unwrap_or(u32::MAX),
        what: format!("cannot resolve a check's package cover: {cause}"),
        fix: fix.into(),
    }
}
