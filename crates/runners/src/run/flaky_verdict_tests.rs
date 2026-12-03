use receipts::{Outcome, Verdict};

use super::flaky_verdict::flaky_verdict;
use crate::{TestEntry, TestOutcome};

fn outcome(verdict: Verdict, reason: &str, exit_code: i32) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code: Some(exit_code) }
}

fn entries(names: &[(&str, bool)]) -> Vec<TestEntry> {
    names
        .iter()
        .map(|(name, flaky)| TestEntry { flaky: *flaky, ..TestEntry::new(*name, TestOutcome::Passed) })
        .collect()
}

#[test]
fn flaky_verdict_turns_a_proven_run_with_flaky_tests_flaky() {
    let five = [("a", true), ("b", true), ("s", false), ("c", true), ("d", true), ("e", true)];
    let rows = [
        ("proven, one flaky", outcome(Verdict::Proven, "", 0), entries(&[("s", false), ("a", true)]),
            outcome(Verdict::Flaky, "flaky: a", 0)),
        ("proven, three flaky", outcome(Verdict::Proven, "", 0), entries(&[("a", true), ("b", true), ("c", true)]),
            outcome(Verdict::Flaky, "flaky: a, b, c", 0)),
        ("proven, five flaky", outcome(Verdict::Proven, "", 0), entries(&five),
            outcome(Verdict::Flaky, "flaky: a, b, c and 2 more", 0)),
        ("proven, none flaky", outcome(Verdict::Proven, "", 0), entries(&[("s", false)]),
            outcome(Verdict::Proven, "", 0)),
        ("failed with a flaky entry", outcome(Verdict::Failed, "", 100), entries(&[("a", true)]),
            outcome(Verdict::Failed, "", 100)),
        ("broken with a flaky entry", outcome(Verdict::Broken, "why", 1), entries(&[("a", true)]),
            outcome(Verdict::Broken, "why", 1)),
    ];
    for (case, given, entries, expected) in rows {
        assert_eq!(flaky_verdict(given, &entries), expected, "{case}");
    }
}
