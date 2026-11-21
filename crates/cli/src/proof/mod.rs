//! proof: the mapping from the checks, receipts and runners crates' answers onto tn's report: which checks a call
//! names, which of the entries the runners crate read each covers, a refused receipt file as a problem, and what
//! `tn status` says of a check from the receipts it is given. It reads nothing from the disk.
mod check_status;
mod cover_of;
mod latest_receipt;
mod problem_from_refused;
mod receipt_report;
mod report_verdict;
mod select_checks;

pub use check_status::check_status;
pub use cover_of::cover_of;
pub use latest_receipt::latest_receipt;
pub use problem_from_refused::problem_from_refused;
pub use receipt_report::receipt_report;
pub use report_verdict::report_verdict;
pub use select_checks::select_checks;

#[cfg(test)]
mod check_status_tests;
#[cfg(test)]
mod cover_of_tests;
#[cfg(test)]
mod latest_receipt_tests;
#[cfg(test)]
mod problem_from_refused_tests;
#[cfg(test)]
mod receipt_report_tests;
#[cfg(test)]
mod report_verdict_tests;
#[cfg(test)]
mod select_checks_tests;
