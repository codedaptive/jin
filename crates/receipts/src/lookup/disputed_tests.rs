use std::collections::{BTreeMap, BTreeSet};

use crate::receipt::{Receipt, Verdict};

use super::Dispute;

/// The tests `dispute` is about (spec s9): each name a `failed` receipt of it failed that a `proven` receipt of it
/// on the same platform passed, sorted, each once across platforms. A dispute is within one platform, so a pass on
/// one platform never pairs with a failure on another. A test the proven runs never ran is not named.
///
/// `ran` gives a receipt's list of test names (`tests-<hash>.txt`), or `None` when the list cannot be read, which
/// names nothing. The list holds every test the run reported, skipped ones too, so `skipped` gives the names of the
/// tests a receipt skipped. A proven receipt that skipped none passed its whole list; one that skipped some passed
/// its list minus its skipped names, and only when `skipped` gives exactly as many names as the receipt counts. A
/// receipt that counts skipped tests but names none, or one that cannot be read, passes nothing.
///
/// In a folder, `ran` is `|r| read_test_list(root, &r.check.id, &r.tests.list)` and `skipped` is
/// `|r| store.full_receipt(&r.id).map(|full| full.skipped_tests)`; at a commit `disputed_tests_at_commit` reads the
/// commit's list and receipt file.
pub fn disputed_tests(
    dispute: &Dispute,
    ran: impl Fn(&Receipt) -> Option<Vec<String>>,
    skipped: impl Fn(&Receipt) -> Option<Vec<String>>,
) -> Vec<String> {
    let of = |verdict: Verdict| dispute.receipts.iter().filter(move |receipt| receipt.outcome.verdict == verdict);
    let mut passed: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for receipt in of(Verdict::Proven) {
        let names = passed_tests(receipt, &ran, &skipped).unwrap_or_default();
        passed.entry(receipt.platform.as_str()).or_default().extend(names);
    }
    let failed: BTreeSet<&String> = of(Verdict::Failed)
        .flat_map(|receipt| {
            let platform_passed = passed.get(receipt.platform.as_str());
            receipt.tests.failures.iter().map(|failure| &failure.name).filter(move |name| {
                platform_passed.is_some_and(|names| names.contains(*name))
            })
        })
        .collect();
    failed.into_iter().cloned().collect()
}

/// The tests proven `receipt` passed: its list minus its skipped names, or `None` when either cannot be known.
fn passed_tests(
    receipt: &Receipt,
    ran: impl Fn(&Receipt) -> Option<Vec<String>>,
    skipped: impl Fn(&Receipt) -> Option<Vec<String>>,
) -> Option<Vec<String>> {
    if receipt.tests.skipped == 0 {
        return ran(receipt);
    }
    let skipped: BTreeSet<String> =
        skipped(receipt).filter(|names| names.len().try_into() == Ok(receipt.tests.skipped))?.into_iter().collect();
    Some(ran(receipt)?.into_iter().filter(|name| !skipped.contains(name)).collect())
}
