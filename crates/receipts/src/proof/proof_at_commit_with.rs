use std::path::Path;

use checks::Check;

use super::{proof_at_commit_trusted, NarrowedProof, ProofError};
use crate::lookup::Narrowing;

/// What commit `rev` proves under the caller's `narrowing` (spec s12): `proof_at_commit_trusted` with the keys trusted
/// at `main`, without the signatures. Each sound check stands on its key among the commit's own receipts of it: a
/// check naming platforms needs a proof from each (spec s12); `--here` counts only receipts made on this platform with
/// these tool versions, and a `fresh` check's receipt counts only when `--max-age` covers its age (spec s12); a check
/// marked `signed` counts only receipts validly signed by a key trusted at `main`; a reach receipt counts only when
/// `narrowing.reach_ok` admits it (spec s13); under `narrowing.require_signature` a receipt without a valid build
/// signature counts as absent, and `narrowing.build` keeps only that build's validly signed receipts (`narrowing_admits`). A
/// check's `receipt` in the proof is its standing receipt when that counts, else `None`.
pub fn proof_at_commit_with(
    repo: &Path,
    rev: &str,
    pinning: &dyn Fn(&Check) -> Vec<String>,
    narrowing: &Narrowing,
) -> Result<NarrowedProof, ProofError> {
    let signed = proof_at_commit_trusted(repo, rev, pinning, narrowing, None)?;
    Ok(NarrowedProof {
        proof: signed.proof,
        standings: signed.standings.into_iter().map(|standing| standing.standing).collect(),
    })
}
