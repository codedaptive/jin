//! disputed_names: the tests a dispute in this folder is about (spec s9).
//! No sibling test: it needs the real directory and store; integration::disputed_verb_tests and
//! integration::show_verb_fresh_dispute_tests cover it.
use receipts::{disputed_tests, read_test_list, Dispute, Store};
use std::path::Path;

/// `receipts::disputed_tests` for `dispute`, with each receipt's list of names read from validation/tensile/ under
/// `top` and its skipped names from its file in the directory or the store (`Store::full_receipt`). A proven
/// receipt whose list cannot be read, or whose skipped names cannot be, passes nothing.
pub(super) fn disputed_names(top: &Path, store: &Store, dispute: &Dispute) -> Vec<String> {
    disputed_tests(
        dispute,
        |receipt| read_test_list(top, &receipt.check.id, &receipt.tests.list),
        |receipt| store.full_receipt(&receipt.id).map(|full| full.skipped_tests),
    )
}
