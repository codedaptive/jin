// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_config::{settings_from_named, PlaceRead};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_runner::TestRun;
use std::{path::Path, sync::Mutex};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn case(file: &str, name: &str) -> (TestCase, Vec<String>) {
    let node = format!("{file}::{name}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

fn passed() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    }
}

#[test]
fn settings_from_named_per_case_controls_launch_run_grouping_for_plain_files() {
    let rows = [
        (
            "unlisted files stay grouped",
            "[]",
            vec![
                vec!["p:tests/solo.py::one", "p:tests/solo.py::two"],
                vec!["p:tests/pair.py::one", "p:tests/pair.py::two"],
            ],
        ),
        (
            "a repository-relative file is normalized and split",
            "['./tests/solo.py']",
            vec![
                vec!["p:tests/solo.py::one"],
                vec!["p:tests/solo.py::two"],
                vec!["p:tests/pair.py::one", "p:tests/pair.py::two"],
            ],
        ),
        (
            "backslash-separated plain files use the same key",
            r"['.\tests\solo.py']",
            vec![
                vec!["p:tests/solo.py::one"],
                vec!["p:tests/solo.py::two"],
                vec!["p:tests/pair.py::one", "p:tests/pair.py::two"],
            ],
        ),
    ];
    for (label, entries, expected) in rows {
        let text = format!("levels = ['rit']\n[feedback]\nper_case = {entries}\n");
        let config = settings_from_named(PlaceRead::Text(text), Path::new("jin.toml")).unwrap();
        let mut launch = Launch { per_case: config.feedback.per_case.into_iter().collect(), ..Launch::default() };
        let cases = [case("tests/solo.py", "one"), case("tests/solo.py", "two"),
            case("tests/pair.py", "one"), case("tests/pair.py", "two")];
        let calls = Mutex::new(Vec::new());
        let mut report = Report::default();
        launch.files = files_of(&cases);
        let db = Memory::default();
        launch.run(&db, &db, "rit", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
            |_| (".".into(), None), |group| {
                calls.lock().unwrap().push(group.iter().map(|case| case.id.clone()).collect::<Vec<_>>());
                Ok(group.iter().map(|_| passed()).collect())
            }).unwrap();
        let mut actual = calls.into_inner().unwrap();
        actual.sort();
        let mut expected: Vec<Vec<String>> = expected.into_iter()
            .map(|group| group.into_iter().map(String::from).collect()).collect();
        expected.sort();
        assert_eq!(actual, expected, "{label}");
        assert!(report.pending.is_empty(), "{label}: {:?}", report.pending);
        assert_eq!(report.ran.len(), 4, "{label}");
    }
}
