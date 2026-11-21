//! The proof at a commit (spec s12): each check's key over the commit's own code and the receipt the commit holds
//! for it, read from git alone.

mod check_proof;
mod commit_proof;
mod commit_receipts;
mod governing_receipt;
mod package_problem;
mod proof_at_commit;
mod proof_error;

pub use check_proof::CheckProof;
pub use commit_proof::CommitProof;
use commit_receipts::commit_receipts;
use governing_receipt::governing_receipt;
pub use package_problem::PackageProblem;
pub use proof_at_commit::proof_at_commit;
pub use proof_error::ProofError;

#[cfg(test)]
mod fixture_receipt;
#[cfg(test)]
use fixture_receipt::fixture_receipt;

#[cfg(test)]
mod check_proof_tests;
#[cfg(test)]
mod commit_proof_tests;
#[cfg(test)]
mod commit_receipts_tests;
#[cfg(test)]
mod governing_receipt_tests;
#[cfg(test)]
mod package_problem_tests;
#[cfg(test)]
mod proof_error_tests;

// Tests on real git run in the integration group: their module name ends in `integration`, which the unit run skips
// (scripts/test_one.sh).
#[cfg(test)]
#[path = "proof_at_commit_tests.rs"]
mod proof_at_commit_integration;
