//! `merge_rerun`: a failed run's outcome and entries with its one rerun of the failing tests folded in (spec s11, a
//! flaky test is rerun once, and recorded).

use receipts::{Outcome, Verdict};

use crate::{TestEntry, TestOutcome};

/// The run's outcome and entries once the tests `names` were rerun alone, `rerun` being that run's outcome and
/// entries, or None when it gave none (it did not exit, or its log could not be read or appended).
///
/// When the rerun is `proven` and each name has at least one rerun entry, all of them passed, the outcome is the
/// rerun's, and each of `entries`' failed tests named in `names` is passed and flaky, keeping the first run's name,
/// place and message. Otherwise the outcome is `first` and no entry is flaky; a failed test that failed again takes
/// the place and message of its first failed rerun entry, and one missing from the rerun, or that passed on it while
/// another failed, keeps its first-run entry. Either way the entries keep their order and none is added.
pub(crate) fn merge_rerun(
    first: Outcome,
    entries: Vec<TestEntry>,
    names: &[String],
    rerun: Option<(Outcome, Vec<TestEntry>)>,
) -> (Outcome, Vec<TestEntry>) {
    let Some((outcome, again)) = rerun else { return (first, entries) };
    let all_passed = |name: &String| {
        named(&again, name).next().is_some() && named(&again, name).all(|entry| entry.outcome == TestOutcome::Passed)
    };
    let passed = outcome.verdict == Verdict::Proven && names.iter().all(all_passed);
    let rerun_failed = |entry: &TestEntry| entry.outcome == TestOutcome::Failed && names.contains(&entry.name);
    let entries = entries
        .into_iter()
        .map(|entry| {
            if !rerun_failed(&entry) {
                return entry;
            }
            if passed {
                return TestEntry { outcome: TestOutcome::Passed, flaky: true, ..entry };
            }
            let failed_again = named(&again, &entry.name).find(|again| again.outcome == TestOutcome::Failed);
            match failed_again.map(|again| (again.place.clone(), again.message.clone())) {
                Some((place, message)) => TestEntry { place, message, ..entry },
                None => entry,
            }
        })
        .collect();
    (if passed { outcome } else { first }, entries)
}

/// The entries of `entries` named `name`.
fn named<'a>(entries: &'a [TestEntry], name: &'a str) -> impl Iterator<Item = &'a TestEntry> {
    entries.iter().filter(move |entry| entry.name == name)
}
