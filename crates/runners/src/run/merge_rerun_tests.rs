use receipts::{Outcome, Verdict};

use super::merge_rerun::merge_rerun;
use crate::{TestEntry, TestOutcome};

fn outcome(verdict: Verdict, exit_code: i32) -> Outcome {
    flaky(verdict, "", exit_code)
}

fn flaky(verdict: Verdict, reason: &str, exit_code: i32) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code: Some(exit_code) }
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
    let w = || entry("t::w", Passed, Some(("t.py:7", "try 1 w")), true);
    let rows = [
        Row {
            case: "passes on the rerun: flaky, first run's place and message",
            entries: vec![x1(), y()],
            names: &["t::x"],
            rerun: Some((outcome(Verdict::Proven, 0), vec![entry("t::x", Passed, None, false)])),
            expected: (
                flaky(Verdict::Flaky, "flaky: t::x", 0),
                vec![entry("t::x", Passed, Some(("t.py:3", "run 1 x")), true), y()],
            ),
        },
        Row {
            case: "the rerun is flaky itself: it passed, flaky",
            entries: vec![x1(), y()],
            names: &["t::x"],
            rerun: Some((
                flaky(Verdict::Flaky, "flaky: t::x", 0),
                vec![entry("t::x", Passed, Some(("t.py:5", "try 1 x")), true)],
            )),
            expected: (
                flaky(Verdict::Flaky, "flaky: t::x", 0),
                vec![entry("t::x", Passed, Some(("t.py:3", "run 1 x")), true), y()],
            ),
        },
        Row {
            case: "a tool-flaky entry stays as it is and is named when the rerun passes",
            entries: vec![x1(), w(), y()],
            names: &["t::x"],
            rerun: Some((outcome(Verdict::Proven, 0), vec![entry("t::x", Passed, None, false)])),
            expected: (
                flaky(Verdict::Flaky, "flaky: t::x, t::w", 0),
                vec![entry("t::x", Passed, Some(("t.py:3", "run 1 x")), true), w(), y()],
            ),
        },
        Row {
            case: "a tool-flaky entry stays as it is when the rerun fails again",
            entries: vec![x1(), w()],
            names: &["t::x"],
            rerun: Some((outcome(Verdict::Failed, 1), vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)])),
            expected: (first(), vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false), w()]),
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
    let unfinished = [
        (
            first(),
            Row {
                case: "in-repository program cannot execute on rerun",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    flaky(
                        Verdict::Broken,
                        "./tools/pytest is in the repository but cannot be executed: exit 126: \
                         ./tools/pytest: Permission denied",
                        126,
                    ),
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(
                        Verdict::Failed,
                        "the rerun of the failing tests could not run: ./tools/pytest is in the repository \
                         but cannot be executed: exit 126: ./tools/pytest: Permission denied",
                        1,
                    ),
                    vec![x1(), y()],
                ),
            },
        ),
        (
            first(),
            Row {
                case: "rerun tool is not available",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    Outcome { verdict: Verdict::NotAvailable, reason: "pytest".to_string(), exit_code: None },
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(Verdict::Failed, "the rerun of the failing tests could not run: pytest", 1),
                    vec![x1(), y()],
                ),
            },
        ),
        (
            flaky(Verdict::Failed, "first failure", 1),
            Row {
                case: "killed rerun",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    Outcome {
                        verdict: Verdict::Hung,
                        reason: "the run was killed by signal 9, which ccjin did not send".to_string(),
                        exit_code: None,
                    },
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(
                        Verdict::Failed,
                        "first failure; the rerun of the failing tests did not finish: the run was killed by signal 9, which ccjin did not send",
                        1,
                    ),
                    vec![x1(), y()],
                ),
            },
        ),
        (
            flaky(Verdict::Failed, "first failure", 1),
            Row {
                case: "hung rerun",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    Outcome {
                        verdict: Verdict::Hung,
                        reason: "no output and almost no CPU for a whole hang window".to_string(),
                        exit_code: None,
                    },
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(
                        Verdict::Failed,
                        "first failure; the rerun of the failing tests did not finish: no output and almost no CPU for a whole hang window",
                        1,
                    ),
                    vec![x1(), y()],
                ),
            },
        ),
        (
            flaky(Verdict::Failed, "first failure", 1),
            Row {
                case: "over-limit rerun",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    Outcome {
                        verdict: Verdict::Hung,
                        reason: "the run passed the check's limit".to_string(),
                        exit_code: None,
                    },
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(
                        Verdict::Failed,
                        "first failure; the rerun of the failing tests did not finish: the run passed the check's limit",
                        1,
                    ),
                    vec![x1(), y()],
                ),
            },
        ),
        (
            flaky(Verdict::Failed, "first failure", 1),
            Row {
                case: "rerun with no reason",
                entries: vec![x1(), y()],
                names: &["t::x"],
                rerun: Some((
                    Outcome { verdict: Verdict::Hung, reason: "".to_string(), exit_code: None },
                    vec![entry("t::x", Failed, Some(("t.py:4", "run 2 x")), false)],
                )),
                expected: (
                    flaky(Verdict::Failed, "first failure; the rerun of the failing tests did not finish", 1),
                    vec![x1(), y()],
                ),
            },
        ),
    ];
    for (first_outcome, row) in rows.into_iter().map(|row| (first(), row)).chain(unfinished) {
        let names: Vec<String> = row.names.iter().map(|name| (*name).to_string()).collect();
        assert_eq!(merge_rerun(first_outcome, row.entries, &names, row.rerun), row.expected, "{}", row.case);
    }
}
