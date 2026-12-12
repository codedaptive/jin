//! proof: the mapping from the checks, receipts and runners crates' answers onto ccjin's report: which checks a call
//! names and the package paths a path selector is matched with, which of the entries the runners crate read each
//! covers and the files its runner pins, a refused receipt file as a problem, the next step for files that are not
//! receipts, a check's report where its standing on a key decides it, a check's report when the receipts matching its
//! code disagree and the sentence that names them, a failed check's report with a dispute on another platform beside
//! it, a check's report when a platform it names has no proof, whether a receipt's or a dispute's tests were not
//! counted, what `ccjin status` says of a check from the receipts it is given, and what `ccjin proven` says of one from
//! the proof at a commit.
//! It reads nothing from the disk but, in `package_paths_at` given a reader made by `EntriesReader::at` with a top
//! folder, a package's manifest whose entry holds only its git id (from that folder, or from git's object store for a
//! path the folder leaves out).
mod answered_by;
mod caller_env_differs;
mod check_changed;
pub(crate) use check_changed::check_changed;
mod check_status;
mod cover_refs_with;
mod dispute_not_counted;
mod dispute_reason;
mod disputed_report;
mod failed_beside_dispute;
mod latest_here;
mod latest_receipt;
mod not_receipt_fix;
mod owed_report;
mod package_paths_at;
mod path_selects;
mod problem_from_refused;
mod proof_report;
mod receipt_read;
mod receipt_report;
mod repo_relative;
mod select_checks;
mod selection_cover;
mod standing_report;
mod status_reads;
mod store_stands;
mod tests_not_counted;

pub(crate) use caller_env_differs::caller_env_differs;
pub use check_status::check_status;
pub use cover_refs_with::cover_refs_with;
pub use dispute_not_counted::dispute_not_counted;
pub use dispute_reason::dispute_reason;
pub use disputed_report::disputed_report;
pub use failed_beside_dispute::failed_beside_dispute;
pub use latest_here::latest_here;
pub use latest_receipt::latest_receipt;
pub use not_receipt_fix::not_receipt_fix;
pub use owed_report::owed_report;
pub use package_paths_at::package_paths_at;
pub use path_selects::path_selects;
pub use problem_from_refused::problem_from_refused;
pub use proof_report::proof_report;
pub use receipt_read::ReceiptRead;
pub use receipt_report::receipt_report;
pub use repo_relative::repo_relative;
pub use select_checks::select_checks;
pub use selection_cover::selection_cover;
pub use standing_report::standing_report;
pub use status_reads::StatusReads;
pub use store_stands::store_stands;
pub use tests_not_counted::tests_not_counted;

#[cfg(test)]
mod answered_by_tests;
#[cfg(test)]
mod caller_env_differs_tests;
#[cfg(test)]
mod check_status_tests;
#[cfg(test)]
mod check_changed_tests;
#[cfg(test)]
mod cover_refs_with_tests;
#[cfg(test)]
mod dispute_not_counted_tests;
#[cfg(test)]
mod dispute_reason_tests;
#[cfg(test)]
mod disputed_report_tests;
#[cfg(test)]
mod failed_beside_dispute_tests;
#[cfg(test)]
mod latest_here_tests;
#[cfg(test)]
mod latest_receipt_tests;
#[cfg(test)]
mod not_receipt_fix_tests;
#[cfg(test)]
mod owed_report_tests;
#[cfg(test)]
mod package_paths_at_tests;
#[cfg(test)]
mod path_selects_tests;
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
mod selection_cover_tests;
#[cfg(test)]
mod standing_report_tests;
#[cfg(test)]
mod store_stands_tests;
#[cfg(test)]
mod tests_not_counted_tests;
