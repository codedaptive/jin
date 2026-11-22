//! with_replaces: a report with the ids its shown receipt replaced when it settled a dispute (spec s9).
//! No sibling test: it needs a real store; integration::disputed_verb_tests covers it.
use receipts::Store;

use crate::report::CheckReport;

/// `report` with `replaces` read from the full receipt of the receipt it names, from `store`; unchanged when it names
/// none or the store cannot read that receipt.
pub(super) fn with_replaces(report: CheckReport, store: &Store) -> CheckReport {
    match report.receipt.as_deref().and_then(|id| store.full_receipt(id)) {
        Some(full) => CheckReport { replaces: full.replaces, ..report },
        None => report,
    }
}
