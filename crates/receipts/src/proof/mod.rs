//! The proof at a commit (spec s12): each check's key over the commit's own code and the receipt the commit holds
//! for it, read from git alone. From the same reading, the base receipt a `--reach` run carries (spec s13). From the
//! commit's tree alone, the tests a dispute is about. From git alone, a commit's check files and its tree
//! (`commit_check_files`), and a `checks::RepoReader` over one commit's tree (`CommitReader`).

mod base_receipt_at;
mod base_receipt_at_narrowed;
mod check_proof;
mod check_read;
mod check_under;
mod commit_check_files;
mod commit_files;
mod commit_files_error;
mod commit_proof;
mod commit_read;
mod commit_reader;
mod commit_reader_new;
mod commit_reader_tree;
mod commit_reader_with_tree;
mod commit_receipt;
mod commit_receipts;
mod disputed_tests_at_commit;
mod governing_receipt;
mod local_proof;
mod narrowed_proof;
mod package_paths;
mod package_problem;
mod proof_at_commit;
mod proof_at_commit_local;
mod proof_at_commit_with;
mod proof_error;
mod read_commit;

pub use base_receipt_at::base_receipt_at;
pub use base_receipt_at_narrowed::base_receipt_at_narrowed;
pub use check_proof::CheckProof;
pub(crate) use check_read::CheckRead;
pub use check_under::check_under;
pub use commit_check_files::commit_check_files;
pub use commit_files::CommitFiles;
pub use commit_files_error::CommitFilesError;
pub use commit_proof::CommitProof;
pub(crate) use commit_read::CommitRead;
pub use commit_reader::CommitReader;
use commit_receipt::CommitReceipt;
use commit_receipts::commit_receipts;
pub use disputed_tests_at_commit::disputed_tests_at_commit;
use governing_receipt::governing_receipt;
pub use local_proof::LocalProof;
pub use narrowed_proof::NarrowedProof;
use package_paths::package_paths;
pub use package_problem::PackageProblem;
pub use proof_at_commit::proof_at_commit;
pub use proof_at_commit_local::proof_at_commit_local;
pub use proof_at_commit_with::proof_at_commit_with;
pub use proof_error::ProofError;
pub(crate) use read_commit::read_commit;

#[cfg(test)]
mod fixture_receipt;
#[cfg(test)]
use fixture_receipt::fixture_receipt;

#[cfg(test)]
mod check_proof_tests;
#[cfg(test)]
mod check_under_tests;
#[cfg(test)]
mod commit_files_error_tests;
#[cfg(test)]
mod commit_proof_tests;
#[cfg(test)]
mod commit_reader_tests;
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
#[path = "proof_at_commit_local_tests.rs"]
mod proof_at_commit_local_integration;

#[cfg(test)]
#[path = "base_receipt_at_tests.rs"]
mod base_receipt_at_integration;

#[cfg(test)]
#[path = "commit_check_files_tests.rs"]
mod commit_check_files_integration;

#[cfg(test)]
#[path = "commit_reader_integration_tests.rs"]
mod commit_reader_integration;
