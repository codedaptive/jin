//! The verbs (spec section 13).

mod dispatch;
mod forget;
mod help;
mod init;
mod init_added;
mod init_ceiling;
mod init_filter;
mod init_listed;
mod init_measure;
mod init_own;
mod own_uses;
mod init_progress;
mod init_questions;
mod init_zoned;
#[cfg(test)]
mod init_added_tests;
#[cfg(test)]
mod init_ceiling_tests;
#[cfg(test)]
mod init_measure_tests;
#[cfg(test)]
mod init_questions_tests;
#[cfg(test)]
mod init_zoned_tests;
mod linked_away;
mod never_asked;
#[cfg(test)]
mod never_asked_tests;
mod new_test;
mod proven;
mod remaining;
mod show;
mod split_uses;
#[cfg(test)]
mod split_uses_tests;
mod tests_for;
mod zone_code;
#[cfg(test)]
mod zone_code_tests;
pub(crate) use dispatch::dispatch;

use cjin_report::Report;

/// Keeps the report assembled so far. Only prove recognizes explicit refusal tags.
/// Every untagged error, including watcher or store failures, is a fault.
pub(crate) fn problem(mut report: Report, error: &str, json: bool, allow_refusal: bool) -> i32 {
    if let Some(finding) = error.strip_prefix("1:").filter(|_| allow_refusal) {
        report.exit = 1;
        report.findings.push(finding.to_owned());
        println!("{}", if json { report.json() } else { report.text() });
        return report.exit;
    }
    let refusal = error.strip_prefix("3:");
    report.exit = if allow_refusal && refusal.is_some() { 3 } else { 4 };
    let message = refusal.or_else(|| error.strip_prefix("4:")).unwrap_or(error);
    let message = match report.refusal.take() {
        Some(local) => format!("{local}\n{message}"),
        None => message.to_owned(),
    };
    if json {
        report.refusal = Some(message);
        println!("{}", report.json());
    } else {
        eprintln!("cjin: {message}");
    }
    report.exit
}
