use super::narrowings_by_here::narrowings_by_here;
use super::proof_by_narrowing::proof_by_narrowing;
use super::shared_versions::shared_versions;
use crate::args::ProvenArgs;
use checks::Check;
use receipts::{LocalProof, NarrowedProof, Narrowing, ProofError, Store};
use std::cell::RefCell;
use std::path::Path;

pub(super) fn narrowed_proof(
    top: &Path,
    rev: &str,
    args: &ProvenArgs,
    store: Option<&Store>,
) -> Result<(LocalProof, Vec<Narrowing>), ProofError> {
    let read = |pinning: &dyn Fn(&Check) -> Vec<String>, narrowing: &Narrowing| {
        if let Some(store) = store {
            return receipts::proof_at_commit_local(top, rev, pinning, narrowing, store);
        }
        let NarrowedProof { proof, standings } = receipts::proof_at_commit_with(top, rev, pinning, narrowing)?;
        Ok(LocalProof { local: vec![false; proof.checks.len()], proof, standings })
    };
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
    let base = read(&recording, &plain)?;
    if !args.here {
        return Ok(proof_by_narrowing(base, &plain, Vec::new()));
    }
    let declared = seen.into_inner();
    let tool_versions = |c: &Check| runners::tool_versions(c, top);
    let versions = shared_versions(&tool_versions);
    let reads = narrowings_by_here(&declared, &versions, plain.max_age_ms, plain.flaky_ok, plain.now_ms)
        .into_iter()
        .map(|(narrowing, ids)| {
            let read = read(&pinning_for, &narrowing)?;
            Ok((narrowing, ids, read))
        })
        .collect::<Result<Vec<_>, ProofError>>()?;
    Ok(proof_by_narrowing(base, &plain, reads))
}

fn pinning_for(check: &Check) -> Vec<String> {
    runners::pinning_files_for(check.runner.as_deref()).iter().map(|path| path.to_string()).collect()
}
