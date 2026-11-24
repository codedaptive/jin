//! The proof at a commit (spec s12): each check's key over the commit's own code and the receipt the commit holds
//! for it, read from git alone; for a check marked `signed`, only a receipt whose `.minisig` verifies under a key
//! trusted at a trusted ref counts (spec s7 guard 4). From the same reading, the base receipt a `--reach` run carries
//! (spec s13).

mod base_receipt_at;
mod base_receipt_at_narrowed;
mod check_proof;
mod check_read;
mod commit_proof;
mod commit_read;
mod commit_receipt;
mod commit_receipts;
mod governing_receipt;
mod narrowed_proof;
mod package_paths;
mod package_problem;
mod proof_at_commit;
mod proof_at_commit_trusted;
mod proof_at_commit_with;
mod proof_error;
mod read_commit;
mod signed_proof;
mod trusted_keys_for;

pub use base_receipt_at::base_receipt_at;
pub use base_receipt_at_narrowed::base_receipt_at_narrowed;
pub use check_proof::CheckProof;
pub(crate) use check_read::CheckRead;
pub use commit_proof::CommitProof;
pub(crate) use commit_read::CommitRead;
use commit_receipt::CommitReceipt;
use commit_receipts::commit_receipts;
use governing_receipt::governing_receipt;
pub use narrowed_proof::NarrowedProof;
use package_paths::package_paths;
pub use package_problem::PackageProblem;
pub use proof_at_commit::proof_at_commit;
pub use proof_at_commit_trusted::proof_at_commit_trusted;
pub use proof_at_commit_with::proof_at_commit_with;
pub use proof_error::ProofError;
pub(crate) use read_commit::read_commit;
pub use signed_proof::SignedProof;
use trusted_keys_for::trusted_keys_for;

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
mod package_paths_tests;
#[cfg(test)]
mod package_problem_tests;
#[cfg(test)]
mod proof_error_tests;

// Tests on real git run in the integration group: their module name ends in `integration`, which the unit run skips
// (scripts/test_one.sh).
#[cfg(test)]
#[path = "proof_at_commit_tests.rs"]
mod proof_at_commit_integration;

#[cfg(test)]
#[path = "proof_at_commit_with_tests.rs"]
mod proof_at_commit_with_integration;

#[cfg(test)]
#[path = "proof_at_commit_trusted_tests.rs"]
mod proof_at_commit_trusted_integration;

#[cfg(test)]
#[path = "base_receipt_at_tests.rs"]
mod base_receipt_at_integration;
