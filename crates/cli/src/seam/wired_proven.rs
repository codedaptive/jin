//! wired_proven: what `tn proven` answers through the receipts crate's proof at a commit (spec s12).
use super::narrowings_by_here::narrowings_by_here;
use super::problem_from_checks::problem_from_checks;
use super::problem_from_signature::{problem_from_signature, DEFAULT_TRUST_REF};
use super::proof_by_narrowing::proof_by_narrowing;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::proof::{pinning_for, problem_from_refused, proof_report};
use crate::report::{CheckReport, Problem};
use checks::Check;
use receipts::{Dispute, FullReceipt, Narrowing, PackageProblem, ProofError, SignedProof};
use std::cell::RefCell;
use std::path::Path;

/// Every check's proof at `args.commit`, from that commit alone (but for the keys of signed checks, below): its check files, its covered code and its own
/// receipts under validation/tensile/, read from git, under `args`' `--sealed`, `--here` and `--max-age`. No store
/// is opened and nothing is checked out, so any commit answers, and without `--here` every clone with the same trusted
/// ref gives the same answer. The working folder is read only to find the repository, and under `--here` for this machine's tools'
/// versions, asked there for each of the commit's checks, and then the answer depends on who asks. A check marked
/// `signed` counts only a receipt whose `.minisig` verifies under a key in validation/tensile.pub at the trusted ref
/// (`--trust`, else main), never at the commit judged, so a key the commit adds does not vouch for it; keys that
/// cannot be read there are a problem in that file naming its fix. The commit's check-file problems, a package
/// cover that cannot be resolved (as a check-file problem naming its fix) and the files under validation/tensile/
/// that are not receipts are answered as problems; a commit with no tensile.toml has nothing to prove. Receipts that
/// disagree on a check's code answer disputed, naming the tests from the commit's own files (`disputed_at_commit`).
pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let (SignedProof { proof, standings }, narrowings, declared) = narrowed_proof(&top, args).map_err(|e| match e {
        ProofError::NoSuchCommit(rev) => SeamError::CommitUnresolved(rev),
        ProofError::Package(problem) => SeamError::Problems(vec![problem_from_package(&problem)]),
        ProofError::Signature(error) => {
            SeamError::Problems(vec![problem_from_checks(&problem_from_signature(&error, args.trust.as_deref()))])
        }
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
    let trust = args.trust.as_deref().unwrap_or(DEFAULT_TRUST_REF);
    let signed = |id: &str| declared.iter().any(|check| check.id == id && check.signed);
    let disputed = |dispute: &Dispute| disputed_at_commit(&top, &proof.commit, dispute);
    Ok(proof
        .checks
        .iter()
        .zip(&standings)
        .zip(&narrowings)
        .map(|((check, standing), narrowing)| {
            proof_report(check, standing, narrowing, args.sealed, signed(&check.check), trust, &disputed)
        })
        .collect())
}

/// The proof at `args.commit` under the keys trusted at `args.trust`, the narrowing each of its checks was asked
/// under (`narrowings[i]` for `proof.checks[i]`), with one time asked, and the commit's checks as declared, recorded
/// from the pinning the first read asks for each. Without `--here` that read answers every check. Under `--here` the
/// commit's checks are known only once it is read; they are then grouped by their own tools' versions on this
/// machine (`narrowings_by_here`), the proof is read once per group, and each check takes its standing from the read
/// made under its own narrowing (`proof_by_narrowing`).
fn narrowed_proof(top: &Path, args: &ProvenArgs) -> Result<(SignedProof, Vec<Narrowing>, Vec<Check>), ProofError> {
    // Every field is set today; the base keeps this literal building when receipts adds a field.
    #[allow(clippy::needless_update)]
    let plain = Narrowing { here: None, max_age_ms: args.max_age_ms, now_ms: receipts::now_ms(), ..Default::default() };
    let trust = args.trust.as_deref();
    let seen: RefCell<Vec<Check>> = RefCell::new(Vec::new());
    let recording = |c: &Check| {
        seen.borrow_mut().push(c.clone());
        pinning_for(c)
    };
    let base = receipts::proof_at_commit_trusted(top, &args.commit, &recording, &plain, trust)?;
    let declared = seen.into_inner();
    if !args.here {
        let (proof, narrowings) = proof_by_narrowing(base, &plain, Vec::new());
        return Ok((proof, narrowings, declared));
    }
    let versions = |c: &Check| runners::tool_versions(c, top);
    let reads = narrowings_by_here(&declared, &versions, plain.max_age_ms, plain.now_ms)
        .into_iter()
        .map(|(narrowing, ids)| {
            let read = receipts::proof_at_commit_trusted(top, &args.commit, &pinning_for, &narrowing, trust)?;
            Ok((narrowing, ids, read))
        })
        .collect::<Result<Vec<_>, ProofError>>()?;
    let (proof, narrowings) = proof_by_narrowing(base, &plain, reads);
    Ok((proof, narrowings, declared))
}

/// The tests `dispute` is about (`receipts::disputed_tests`), read from `commit` alone: each receipt's list of names
/// at validation/tensile/<check>/tests-<list>.txt there, and its skipped names from its own `<id>.json` there. That
/// file is read only for its skipped names; its id is not checked again here, since the proof already read and
/// checked that receipt. A git error, a missing file or one that does not read gives that receipt nothing.
fn disputed_at_commit(top: &Path, commit: &str, dispute: &Dispute) -> Vec<String> {
    let blob = |path: String| procio::blob_at(top, commit, Path::new(&path)).ok().flatten();
    receipts::disputed_tests(
        dispute,
        |r| {
            let list = blob(format!("validation/tensile/{}/tests-{}.txt", r.check.id, r.tests.list))?;
            Some(String::from_utf8(list).ok()?.lines().map(str::to_owned).collect())
        },
        |r| {
            let bytes = blob(format!("validation/tensile/{}/{}.json", r.check.id, r.id))?;
            serde_json::from_slice::<FullReceipt>(&bytes).ok().map(|full| full.skipped_tests)
        },
    )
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
