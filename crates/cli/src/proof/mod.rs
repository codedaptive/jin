//! proof: the mapping from the checks, receipts and runners crates' answers onto tn's report: which checks a call
//! names, which of the entries the runners crate read each covers and the files its runner pins, a folder's listing
//! worked out from a repository's paths, a refused receipt file as a problem, a check's report where its standing on
//! a key decides it, a check's report when the receipts matching its code disagree, a failed check's report with a
//! dispute on another platform beside it, a check's report when a platform it names has no proof, a signed check's
//! report where the receipt shown has no trusted signature, what `tn status` says of a check from the receipts it is
//! given, and what `tn proven` says of one from the proof at a commit. It reads nothing from the disk.
mod check_status;
mod cover_of;
mod disputed_report;
mod failed_beside_dispute;
mod folder_listing;
mod latest_receipt;
mod owed_report;
mod pinning_for;
mod problem_from_refused;
mod proof_report;
mod receipt_report;
mod repo_relative;
mod select_checks;
mod signature_report;
mod standing_report;
mod status_reads;

pub use check_status::check_status;
pub use cover_of::cover_of;
pub use disputed_report::disputed_report;
pub use failed_beside_dispute::failed_beside_dispute;
pub(crate) use folder_listing::folder_listing;
pub use latest_receipt::latest_receipt;
pub use owed_report::owed_report;
pub use pinning_for::pinning_for;
pub use problem_from_refused::problem_from_refused;
pub use proof_report::proof_report;
pub use receipt_report::receipt_report;
pub use repo_relative::repo_relative;
pub use select_checks::select_checks;
pub use signature_report::signature_report;
pub use standing_report::standing_report;
pub use status_reads::StatusReads;

#[cfg(test)]
mod check_status_tests;
#[cfg(test)]
mod cover_of_tests;
#[cfg(test)]
mod disputed_report_tests;
#[cfg(test)]
mod failed_beside_dispute_tests;
#[cfg(test)]
mod folder_listing_tests;
#[cfg(test)]
mod latest_receipt_tests;
#[cfg(test)]
mod owed_report_tests;
#[cfg(test)]
mod pinning_for_tests;
#[cfg(test)]
mod problem_from_refused_tests;
#[cfg(test)]
mod proof_report_tests;
#[cfg(test)]
mod receipt_report_tests;
#[cfg(test)]
mod repo_relative_tests;
#[cfg(test)]
mod select_checks_tests;
#[cfg(test)]
mod signature_report_tests;
#[cfg(test)]
mod standing_report_tests;
