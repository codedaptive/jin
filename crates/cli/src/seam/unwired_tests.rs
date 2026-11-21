use super::{Proving, SeamError, Unwired};
use crate::args::{ProvenArgs, RunArgs, StatusArgs};
use std::path::Path;

// A folder that does not exist: Unwired must answer without reading it.
const NOWHERE: &str = "/nonexistent/tensile-unwired-test";

#[test]
fn checks_waits_on_the_checks_crate() {
    assert_eq!(
        Unwired.checks(Path::new(NOWHERE)),
        Err(SeamError::NotBuilt { lane: "checks", api: "read and check every tensile.toml" })
    );
}

#[test]
fn status_waits_on_the_receipts_lookup() {
    assert_eq!(
        Unwired.status(Path::new(NOWHERE), &StatusArgs::default()),
        Err(SeamError::NotBuilt {
            lane: "receipts",
            api: "look up the receipt that answers each check and what changed since it",
        })
    );
}

#[test]
fn proven_waits_on_proof_at_a_commit() {
    let args = ProvenArgs { commit: "HEAD".to_string(), ..Default::default() };
    assert_eq!(
        Unwired.proven(Path::new(NOWHERE), &args),
        Err(SeamError::NotBuilt { lane: "receipts", api: "read proof at a commit from its own receipts" })
    );
}

#[test]
fn run_waits_on_the_runners_crate_for_checks_and_adhoc_alike() {
    let want = Err(SeamError::NotBuilt { lane: "runners", api: "run a check and write its receipt" });
    assert_eq!(Unwired.run(Path::new(NOWHERE), &RunArgs::default()), want);
    let adhoc = RunArgs { adhoc: Some(vec!["make".to_string(), "test".to_string()]), ..Default::default() };
    assert_eq!(Unwired.run(Path::new(NOWHERE), &adhoc), want);
}
