use receipts::{Outcome, Verdict};

use super::merge_rerun::merge_rerun;
use crate::{TestEntry, TestOutcome};

fn outcome(verdict: Verdict, exit_code: i32) -> Outcome {
    Outcome { verdict, reason: String::new(), exit_code: Some(exit_code) }
}

fn entry(name: &str, outcome: TestOutcome, failure: Option<(&str, &str)>, flaky: bool) -> TestEntry {
    TestEntry {
        place: failure.map(|(place, _)| place.to_string()),
        message: failure.map(|(_, message)| message.to_string()),
        flaky,
        ..TestEntry::new(name, outcome)
    }
}

struct Row {
    case: &'static str,
    entries: Vec<TestEntry>,
    names: &'static [&'static str],
    rerun: Option<(Outcome, Vec<TestEntry>)>,
    expected: (Outcome, Vec<TestEntry>),
}

#[test]
fn merge_rerun_folds_the_one_rerun_into_the_first_run() {
    use TestOutcome::{Failed, Passed};
    let first = || outcome(Verdict::Failed, 1);
    let x1 = || entry("t::x", Failed, Some(("t.py:3", "run 1 x")), false);
    let z1 = || entry("t::z", Failed, Some(("t.py:9", "run 1 z")), false);
    let y = || entry("t::y", Passed, None, false);
    let rows = [
        Row {
            case: "passes on the rerun: flaky, first run's place and message",
            entries: vec![x1(), y()],
            names: &["t::x"],
            rerun: Some((outcome(Verdict::Proven, 0), vec![entry("t::x", Passed, None, false)])),
            expected: (
                outcome(Verdict::Proven, 0),
                vec![entry("t::x", Passed, Some(("t.py:3", "run 1 x")), true), y()],
            ),
        },
        Row {
            case: "fails again: the rerun's place and message",
            entries: vec![x1(), y()],
            names: &["t::x"],
            rerun: Some((outcome(Verdict::Failed, 1), vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)])),
            expected: (first(), vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false), y()]),
        },
        Row {
            case: "one name missing from a proven rerun: nothing passes",
            entries: vec![x1(), z1()],
            names: &["t::x", "t::z"],
            rerun: Some((outcome(Verdict::Proven, 0), vec![entry("t::x", Passed, None, false)])),
            expected: (first(), vec![x1(), z1()]),
        },
        Row {
            case: "one passes while another fails again",
            entries: vec![x1(), y(), z1()],
            names: &["t::x", "t::z"],
            rerun: Some((
                outcome(Verdict::Failed, 1),
                vec![
                    entry("t::x", Passed, None, false),
                    entry("t::z", Failed, Some(("t.py:10", "run 2 z")), false),
                    entry("t::z", Failed, Some(("t.py:11", "run 2 z again")), false),
                ],
            )),
            expected: (first(), vec![x1(), y(), entry("t::z", Failed, Some(("t.py:10", "run 2 z")), false)]),
        },
        Row {
            case: "no rerun result",
            entries: vec![x1(), y()],
            names: &["t::x"],
            rerun: None,
            expected: (first(), vec![x1(), y()]),
        },
    ];
    for row in rows {
        let names: Vec<String> = row.names.iter().map(|name| (*name).to_string()).collect();
        assert_eq!(merge_rerun(first(), row.entries, &names, row.rerun), row.expected, "{}", row.case);
    }
}
