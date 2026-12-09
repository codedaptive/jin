//! replaces_and_settles: what a run's receipt names in `replaces` and `settles` (spec s7).
use receipts::Verdict;

/// The run's `(replaces, settles)`: `replaces` is `found`, the same-key directory receipts it stands in place of,
/// in their order, followed by each id of `settles` not already in it; `settles`, the disputed receipts the run
/// settles, is returned unchanged. So `settles` is always a subset of `replaces`: receipts does not check that, and
/// cli ensures it here. A `not available` run writes nothing and replaces nothing (spec s7), so it names neither.
pub(super) fn replaces_and_settles(
    found: Vec<String>,
    settles: Vec<String>,
    verdict: &Verdict,
) -> (Vec<String>, Vec<String>) {
    if *verdict == Verdict::NotAvailable {
        return (Vec::new(), Vec::new());
    }
    let mut replaces = found;
    for id in &settles {
        if !replaces.contains(id) {
            replaces.push(id.clone());
        }
    }
    (replaces, settles)
}
