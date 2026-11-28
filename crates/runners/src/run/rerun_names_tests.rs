use checks::Kind;
use receipts::{Outcome, Verdict};

use super::reader::Reader;
use super::rerun_names::rerun_names;
use super::test_check::check;
use crate::{TestEntry, TestOutcome};

struct Row {
    case: &'static str,
    reader: Reader,
    run: &'static [&'static str],
    verdict: Verdict,
    reason: &'static str,
    entries: &'static [(&'static str, TestOutcome)],
    expected: Option<&'static [&'static str]>,
}

#[test]
fn rerun_names_gives_the_failed_tests_of_a_narrowable_failed_run() {
    use TestOutcome::{Failed, Passed, Skipped};
    let pytest = &["pytest", "-v"];
    let cargo = &["cargo", "test"];
    let rows = [
        Row {
            case: "pytest failures, once each in first-seen order",
            reader: Reader::Pytest,
            run: pytest,
            verdict: Verdict::Failed,
            reason: "",
            entries: &[
                ("a.py::z", Failed),
                ("a.py::y", Passed),
                ("a.py::x", Failed),
                ("a.py::z", Failed),
                ("a.py::s", Skipped),
            ],
            expected: Some(&["a.py::z", "a.py::x"]),
        },
        Row {
            case: "cargo failure",
            reader: Reader::Cargo,
            run: cargo,
            verdict: Verdict::Failed,
            reason: "",
            entries: &[("adds", Failed), ("subtracts", Passed)],
            expected: Some(&["adds"]),
        },
        Row {
            case: "build failure",
            reader: Reader::Cargo,
            run: cargo,
            verdict: Verdict::Failed,
            reason: "the build failed: error[E0308]",
            entries: &[("adds", Failed)],
            expected: None,
        },
        Row {
            case: "proven",
            reader: Reader::Pytest,
            run: pytest,
            verdict: Verdict::Proven,
            reason: "",
            entries: &[("a.py::x", Passed)],
            expected: None,
        },
        Row {
            case: "hung",
            reader: Reader::Pytest,
            run: pytest,
            verdict: Verdict::Hung,
            reason: "no output and almost no CPU for a whole hang window",
            entries: &[("a.py::x", Failed)],
            expected: None,
        },
        Row {
            case: "crashed: killed by a signal ccjin did not send",
            reader: Reader::Cargo,
            run: cargo,
            verdict: Verdict::Broken,
            reason: "the run was killed by signal 11, which ccjin did not send",
            entries: &[("adds", Failed)],
            expected: None,
        },
        Row {
            case: "no results",
            reader: Reader::Cargo,
            run: cargo,
            verdict: Verdict::NoTests,
            reason: "",
            entries: &[("adds", Failed)],
            expected: None,
        },
        Row {
            case: "no failed entry",
            reader: Reader::Pytest,
            run: pytest,
            verdict: Verdict::Failed,
            reason: "",
            entries: &[("a.py::x", Passed)],
            expected: None,
        },
        Row {
            case: "junit runner",
            reader: Reader::Junit,
            run: &["./gradlew", "test"],
            verdict: Verdict::Failed,
            reason: "",
            entries: &[("t", Failed)],
            expected: None,
        },
        Row {
            case: "make test",
            reader: Reader::Pytest,
            run: &["make", "test"],
            verdict: Verdict::Failed,
            reason: "",
            entries: &[("a.py::x", Failed)],
            expected: None,
        },
    ];
    for row in rows {
        let runner = row.reader.runner().map(|runner| runner.name);
        let outcome = Outcome { verdict: row.verdict, reason: row.reason.to_string(), exit_code: Some(1) };
        let entries: Vec<TestEntry> =
            row.entries.iter().map(|(name, outcome)| TestEntry::new(*name, *outcome)).collect();
        let expected = row.expected.map(|names| names.iter().map(|name| (*name).to_string()).collect::<Vec<_>>());
        let got = rerun_names(&check(Kind::Test, runner, row.run), row.reader, &outcome, &entries);
        assert_eq!(got, expected, "{}", row.case);
    }
}
