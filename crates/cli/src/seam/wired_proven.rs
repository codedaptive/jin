//! wired_proven: what `tn proven` answers through the receipts crate's proof at a commit (spec s12).
use super::narrowings_by_here::narrowings_by_here;
use super::problem_from_checks::problem_from_checks;
use super::proof_by_narrowing::proof_by_narrowing;
use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::{check_folder, slash_text};
use crate::proof::{pinning_for, problem_from_refused, proof_report};
use crate::report::{CheckReport, Problem};
use ccvcslib::{GitVcs, Revision, Vcs};
use checks::Check;
use receipts::{Dispute, FullReceipt, NarrowedProof, Narrowing, PackageProblem, ProofError};
use std::cell::RefCell;
use std::path::Path;

/// Every check's proof at `args.commit`, from that commit alone: its check files, its covered code and its own
/// receipts under validation/tensile/, read from git, under `args`' `--sealed`, `--here` and `--max-age`. No store
/// is opened and nothing is checked out, so any commit answers, and without `--here` every clone gives the same
/// answer. The working folder is read only to find the repository, and under `--here` for this machine's tools'
/// versions, asked there for each of the commit's checks, and then the answer depends on who asks. Only a receipt
/// validly signed by the build that made it counts, whatever that build; any other leaves its platform absent, an older receipt on it not reached, so it leaves
/// the check unproven, never failed. The commit's check-file problems, a package cover that cannot be resolved (as a
/// check-file problem naming its fix) and the files under validation/tensile/ that are not receipts are answered as
/// problems; a commit with no tensile.toml has nothing to prove. Receipts that disagree on a check's code answer
/// disputed, naming the tests from the commit's own files (`disputed_at_commit`).
pub(crate) fn wired_proven(folder: &Path, args: &ProvenArgs) -> Result<Vec<CheckReport>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let (NarrowedProof { proof, standings }, narrowings) = narrowed_proof(&top, args).map_err(|e| match e {
        ProofError::NoSuchCommit(rev) => SeamError::CommitUnresolved(rev),
        ProofError::Package(problem) => SeamError::Problems(vec![problem_from_package(&problem)]),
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
    let disputed = |dispute: &Dispute| disputed_at_commit(&top, &proof.commit, dispute);
    Ok(proof
        .checks
        .iter()
        .zip(&standings)
        .zip(&narrowings)
        .map(|((check, standing), narrowing)| proof_report(check, standing, narrowing, args.sealed, &disputed))
        .collect())
}

/// The proof at `args.commit` and the narrowing each of its checks was asked under (`narrowings[i]` for
/// `proof.checks[i]`), with one time asked; receipts' lookup requires a valid build signature of every receipt (any build). Without
/// `--here` one read answers every check. Under `--here` the commit's checks, recorded from the pinning that first
/// read asks for each, are grouped by their own tools' versions on this machine (`narrowings_by_here`), the proof is
/// read once per group, and each check takes its standing from the read made under its own narrowing
/// (`proof_by_narrowing`).
fn narrowed_proof(top: &Path, args: &ProvenArgs) -> Result<(NarrowedProof, Vec<Narrowing>), ProofError> {
    let plain = Narrowing {
        here: None,
        max_age_ms: args.max_age_ms,
        now_ms: receipts::now_ms(),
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
    let versions = |c: &Check| runners::tool_versions(c, top);
    let reads = narrowings_by_here(&declared, &versions, plain.max_age_ms, plain.now_ms)
        .into_iter()
        .map(|(narrowing, ids)| {
            let read = receipts::proof_at_commit_with(top, &args.commit, &pinning_for, &narrowing)?;
            Ok((narrowing, ids, read))
        })
        .collect::<Result<Vec<_>, ProofError>>()?;
    Ok(proof_by_narrowing(base, &plain, reads))
}

/// The tests `dispute` is about (`receipts::disputed_tests`), read from `commit` alone: each receipt's list of names
/// in its test list there (`receipts::test_list_name`), and its skipped names from its own `<id>.json` there, each
/// from the check's folder or else its legacy folder (`check_at_commit`). That file is read only for its skipped
/// names; its id is not checked again here, since the proof already read and checked that receipt. A git error, a
/// missing file or one that does not read gives that receipt nothing.
fn disputed_at_commit(top: &Path, commit: &str, dispute: &Dispute) -> Vec<String> {
    let revision = Revision(commit.to_string());
    receipts::disputed_tests(
        dispute,
        |r| {
            let list = check_at_commit(top, &revision, &r.check.id, &receipts::test_list_name(&r.tests.list))?;
            Some(String::from_utf8(list).ok()?.lines().map(str::to_owned).collect())
        },
        |r| {
            let bytes = check_at_commit(top, &revision, &r.check.id, &format!("{}.json", r.id))?;
            serde_json::from_slice::<FullReceipt>(&bytes).ok().map(|full| full.skipped_tests)
        },
    )
}

/// The file `name` of check `check_id` at `revision`: from the check's folder (`check_folder`), else from its
/// legacy folder, the one named by the raw id beside it, which receipts still reads (`receipts::legacy_check_folder`;
/// none for an id that is not a plain name, or names the same folder). The first found wins; a git error counts as
/// not found.
fn check_at_commit(top: &Path, revision: &Revision, check_id: &str, name: &str) -> Option<Vec<u8>> {
    let mapped = check_folder(check_id);
    let read = |folder: &str| {
        GitVcs::default().file_bytes_at_revision(top, revision, &format!("{folder}/{name}")).ok().flatten()
    };
    read(&mapped).or_else(|| {
        let legacy = receipts::legacy_check_folder(Path::new(&mapped), check_id).map(|p| slash_text(&p))?;
        read(&legacy)
    })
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
