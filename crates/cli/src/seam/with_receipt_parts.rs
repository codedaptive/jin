//! with_receipt_parts: a report with the parts of its shown receipt that only the full receipt holds: the ids it
//! stands in place of under the same key (spec s7), the disputed ids it settled (spec s9) and its named numbers
//! (spec s15).
//! No sibling unit test: its callers pass a real store's read. The ZITs integration::disputed_verb_tests (settles)
//! and integration::run_verb_measure_tests::run_verb_measure_records_and_reports_numbers (numbers) cover it.
use receipts::FullReceipt;

use crate::report::CheckReport;

/// `report` with `replaces`, `settles` and `numbers` read from `full` of the receipt id it names (`Store::full_receipt`,
/// or a read of that receipt's file); unchanged when it names none or `full` gives none.
pub(super) fn with_receipt_parts(report: CheckReport, full: &dyn Fn(&str) -> Option<FullReceipt>) -> CheckReport {
    match report.receipt.as_deref().and_then(full) {
        Some(full) => CheckReport { replaces: full.replaces, settles: full.settles, numbers: full.numbers, ..report },
        None => report,
    }
}
