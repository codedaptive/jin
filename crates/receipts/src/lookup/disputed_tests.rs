use std::collections::BTreeSet;

use crate::receipt::{Receipt, Verdict};

use super::Dispute;

/// The tests `dispute` is about (spec s9): each name a `failed` receipt of it failed that a `proven` receipt of it
/// passed, sorted, each once. A test the proven runs never ran is not named.
///
/// `ran` gives a receipt's list of test names (`tests-<hash>.txt`; in a folder, `read_test_list`), or `None` when
/// the list cannot be read, which names nothing. A proven receipt's list counts as its passed tests only when it
/// skipped none: the list holds every test the run reported, skipped ones too, and a receipt does not say which
/// were skipped.
pub fn disputed_tests(dispute: &Dispute, ran: impl Fn(&Receipt) -> Option<Vec<String>>) -> Vec<String> {
    let of = |verdict: Verdict| dispute.receipts.iter().filter(move |receipt| receipt.outcome.verdict == verdict);
    let passed: BTreeSet<String> =
        of(Verdict::Proven).filter(|receipt| receipt.tests.skipped == 0).filter_map(&ran).flatten().collect();
    let failed: BTreeSet<&String> =
        of(Verdict::Failed).flat_map(|receipt| receipt.tests.failures.iter().map(|failure| &failure.name)).collect();
    failed.into_iter().filter(|name| passed.contains(*name)).cloned().collect()
}
