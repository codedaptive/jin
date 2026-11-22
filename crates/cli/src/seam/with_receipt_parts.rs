//! with_receipt_parts: a report with the parts of its shown receipt that only the full receipt holds: the ids it
//! replaced when it settled a dispute (spec s9) and its named numbers (spec s15).
//! No sibling unit test: it needs a real store. The ZITs integration::disputed_verb_tests (replaces) and
//! integration::run_verb_measure_tests::run_verb_measure_records_and_reports_numbers (numbers) cover it.
use receipts::Store;

use crate::report::CheckReport;

/// `report` with `replaces` and `numbers` read from the full receipt of the receipt it names, from `store`;
/// unchanged when it names none or the store cannot read that receipt.
pub(super) fn with_receipt_parts(report: CheckReport, store: &Store) -> CheckReport {
    match report.receipt.as_deref().and_then(|id| store.full_receipt(id)) {
        Some(full) => CheckReport { replaces: full.replaces, numbers: full.numbers, ..report },
        None => report,
    }
}
