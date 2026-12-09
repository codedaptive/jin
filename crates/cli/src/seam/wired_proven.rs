//! wired_proven: what `ccjin proven` answers through the receipts crate's proof at a commit (spec s12).
use super::narrowings_by_here::narrowings_by_here;
use super::not_receipt_report::not_receipt_report;
use super::not_receipts_of::not_receipts_of;
use super::problem_from_checks::problem_from_checks;
use super::proof_by_narrowing::proof_by_narrowing;
use super::proven_refusals::proven_refusals;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_versions::shared_versions;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::proof::{problem_from_refused, proof_report};
use crate::report::{CheckReport, Problem};
use ccvcslib::{GitVcs, Vcs};
use checks::Check;
use receipts::{Dispute, NarrowedProof, Narrowing, PackageProblem, ProofError};
use std::cell::RefCell;
use std::path::Path;

/// Every check's proof at `args.commit`, from that commit alone: its check files, its covered code and its own receipts
/// under validation/jin/, read from git, under `args`' `--sealed`, `--here`, `--max-age` and `--flaky-ok`. No store is
/// opened and nothing is checked out, so any commit answers, and without `--here` every clone gives the same answer.
/// The working folder is read only to find the repository, and under `--here` for this machine's tools' versions, asked
/// there once for each set of the commit's checks that ask them the same way (`shared_versions`), and then the answer
/// depends on who asks. Only a receipt validly signed by the
/// build that made it counts, whatever that build; any other leaves its platform absent, an older receipt on it not
/// reached, so it leaves the check unproven, never failed. The commit's check-file problems and a package cover that
/// cannot be resolved (as a check-file problem naming its fix) are answered as problems (exit 2). A check whose folder
/// under validation/jin/ at the commit holds a file that is not a receipt (`not_receipts_of`) answers unproven naming
/// each such file (`not_receipt_report`, spec s7), with only its id, kind, level and `here` kept from its proof; such a
/// file in a folder none of the commit's checks owns costs nothing. A receipt file at the commit that git cannot read
/// stops the commit read, so the commit is not vouched for: a broken answer (exit 5, the git error as the reason).
/// Should receipts report one as refused with `ReceiptFileError::Io`, it is named as one it could not read (exit 5,
/// `proven_refusals`) unless another problem gives 2, when it is listed after them. A commit with no jin.toml has
/// nothing to prove. Receipts that disagree on a check's code answer disputed, naming the tests from the commit's own
/// files (`receipts::disputed_tests_at_commit`).
pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let (NarrowedProof { proof, standings }, narrowings) = narrowed_proof(&top, args).map_err(|e| match e {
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
        .map(|((check, standing), narrowing)| {
            let report = proof_report(check, standing, narrowing, args.sealed, &disputed);
            let not_receipts = not_receipts_of(&proof.refused, &check.check);
            if not_receipts.is_empty() {
                return report;
            }
            let problems: Vec<_> = not_receipts.into_iter().map(|e| problem_from_refused(&top, e)).collect();
            let CheckReport { id, kind, level, here, .. } = report;
            not_receipt_report(CheckReport { id, kind, level, here, ..CheckReport::default() }, &problems)
        })
        .collect())
}

/// The proof at `args.commit` and the narrowing each of its checks was asked under (`narrowings[i]` for
/// `proof.checks[i]`), with one time asked; receipts' lookup requires a valid build signature of every receipt (any
/// build). Without `--here` one read answers every check. Under `--here` the commit's checks, recorded from the pinning
/// that first read asks for each, are grouped by their own tools' versions on this machine (`narrowings_by_here`), the
/// proof is read once per group, and each check takes its standing from the read made under its own narrowing
/// (`proof_by_narrowing`).
fn narrowed_proof(top: &Path, args: &ProvenArgs) -> Result<(NarrowedProof, Vec<Narrowing>), ProofError> {
    let plain = Narrowing {
        here: None,
        max_age_ms: args.max_age_ms,
        now_ms: receipts::now_ms(),
        flaky_ok: args.flaky_ok,
        ..Default::default()
    };
    let seen: RefCell<Vec<Check>> = RefCell::new(Vec::new());
    let recording = |c: &Check| {
        seen.borrow_mut().push(c.clone());
        pinning_for(c)
    };
    let base = receipts::proof_at_commit_with(top, &args.commit, &recording, &plain)?;
    if !args.here {
        return Ok(proof_by_narrowing(base, &plain, Vec::new()));
    }
    let declared = seen.into_inner();
    let tool_versions = |c: &Check| runners::tool_versions(c, top);
    let versions = shared_versions(&tool_versions);
    let reads = narrowings_by_here(&declared, &versions, plain.max_age_ms, plain.flaky_ok, plain.now_ms)
        .into_iter()
        .map(|(narrowing, ids)| {
            let read = receipts::proof_at_commit_with(top, &args.commit, &pinning_for, &narrowing)?;
            Ok((narrowing, ids, read))
        })
        .collect::<Result<Vec<_>, ProofError>>()?;
    Ok(proof_by_narrowing(base, &plain, reads))
}

/// The files that pin the toolchain of `check`'s registered runner (`runners::pinning_files_for`), which its
/// covered code includes whatever it declares; none for a runner it does not know or none.
fn pinning_for(check: &Check) -> Vec<String> {
    runners::pinning_files_for(check.runner.as_deref()).iter().map(|path| path.to_string()).collect()
}

/// A package cover that cannot be resolved, as a problem where the check that names the package is declared: its
/// check file and the line and column of its `id` value. Every `checks::package_cover` error a proof can reach ends
/// ": <fix>", so the part after the last ": " is the fix.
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
