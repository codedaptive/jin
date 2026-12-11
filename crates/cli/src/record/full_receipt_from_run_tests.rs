use std::path::PathBuf;

use checks::{Check, CheckIndex, Cover, Kind};
use receipts::{
    CoverEntry, DurationWord, EntryContent, FailingTest, LogPart, Number, Outcome, OutsideEntry, OutsideState, RunScope,
    ScrubContext, TimeAnswer, Verdict,
};
use runners::{CheckRun, CoveredCode, TestEntry, TestOutcome};

use super::fixture_check::check;
use super::{full_receipt_from_run, RunInputs};

fn covered() -> CoveredCode {
    CoveredCode {
        entries: vec![CoverEntry { path: "src/a.rs".into(), content: EntryContent::file(false, "a".into()) }],
        hash: "feed".into(),
    }
}

fn proven_run(entries: Vec<TestEntry>, report: Option<procio::RunReport>) -> CheckRun {
    CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        entries,
        report,
        code_before: Some("c0de".into()),
        code_after: Some("c0de".into()),
        ..CheckRun::default()
    }
}

fn inputs(replaces: Vec<String>, numbers: Vec<Number>) -> RunInputs {
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 1_700_000_000_000,
        platform: "linux-x86_64".into(),
        machine: "a1b2c3d4e5f6".into(),
        tools: Default::default(),
        commit: Some("9f3e".into()),
        clean: Some(true),
        sealed: false,
        earlier_list: None,
        replaces,
        settles: Vec::new(),
        numbers,
        log: LogPart::default(),
        build: TimeAnswer::NotObserved,
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
        outside: Vec::new(),
        caller_env: Default::default(),
    }
}

#[test]
fn full_receipt_from_run_carries_the_numbers_and_replaces_and_no_reproduces() {
    let speed = Number { name: "speed".into(), value: 100.0, unit: "ops".into() };
    let id = "0123456789abcdef".to_string();
    let earlier = "fedcba9876543210".to_string();
    let venv = OutsideEntry { entry: "/lab/venv".into(), state: OutsideState::Folder { digest: "ab12".into() } };
    let caller_env: std::collections::BTreeMap<String, Option<String>> =
        [("CI".to_string(), Some("d009fb1ae9d18278".to_string())), ("HOME_LAB".to_string(), None)].into();
    let inputs = RunInputs {
        settles: vec![id.clone()],
        outside: vec![venv],
        caller_env,
        ..inputs(vec![earlier, id], vec![speed.clone()])
    };
    let full = full_receipt_from_run(&check(), &CheckIndex::new(&[]), &covered(), None, &proven_run(Vec::new(), None), &inputs);
    for (input, expected) in [(true, true), (false, false)] {
        let run = CheckRun { tests_not_counted: input, ..proven_run(Vec::new(), None) };
        let full = full_receipt_from_run(&check(), &CheckIndex::new(&[]), &covered(), None, &run, &inputs);
        assert_eq!(full.not_counted, expected, "tests_not_counted={input}");
    }
    assert_eq!(full.receipt.log, LogPart::default());
    assert_eq!(full.settles, vec!["0123456789abcdef".to_string()]);
    assert_eq!(
        full.receipt.code.outside,
        vec![OutsideEntry { entry: "/lab/venv".into(), state: OutsideState::Folder { digest: "ab12".into() } }]
    );
    assert_eq!(
        full.receipt.code.caller_env,
        [("CI".to_string(), Some("d009fb1ae9d18278".to_string())), ("HOME_LAB".to_string(), None)].into()
    );
    assert_eq!(
        (full.numbers, full.replaces, full.reproduces, full.receipt.id),
        (vec![speed], vec!["fedcba9876543210".to_string(), "0123456789abcdef".to_string()], None, String::new())
    );
}

#[test]
fn full_receipt_from_run_carries_staged_log_and_build_time() {
    let rows = [
        ("measured", TimeAnswer::Measured(0.52), DurationWord::Measured, Some(0.52)),
        ("not observed", TimeAnswer::NotObserved, DurationWord::NotObserved, None),
        ("pending", TimeAnswer::Pending, DurationWord::NotObserved, None),
    ];
    let mut failures = Vec::new();
    for (name, build, word, seconds) in rows {
        let mut inputs = inputs(Vec::new(), Vec::new());
        inputs.log = LogPart { chars: 3, hash: "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68".into() };
        inputs.build = build;
        let receipt = full_receipt_from_run(&check(), &CheckIndex::new(&[]), &covered(), None, &proven_run(Vec::new(), None), &inputs).receipt;
        if receipt.log != inputs.log || receipt.time.build_seconds != seconds || receipt.durations.map(|d| d.build) != Some(word) {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "staged log and build cases failed: {failures:?}");
}

#[test]
fn full_receipt_from_run_lists_a_flaky_runs_flaky_tests_with_the_reruns_outcome() {
    let entry = |name: &str, place: Option<&str>, message: Option<&str>, flaky| TestEntry {
        name: name.into(),
        outcome: TestOutcome::Passed,
        place: place.map(Into::into),
        message: message.map(Into::into),
        flaky,
    };
    let entries = vec![
        entry("a::first", Some("tests/a.rs:7"), Some("first mismatch"), true),
        entry("a::second", None, None, true),
        entry("a::plain", None, None, false),
    ];
    let first_failed =
        procio::RunReport { outcome: procio::Outcome::Exited { code: 101 }, wall: Default::default(), cpu: None };
    // A run with a test that passed only when run again is flaky (spec s9); the receipt keeps the run's outcome.
    let flaky = Outcome { verdict: Verdict::Flaky, reason: String::new(), exit_code: Some(0) };
    let run = CheckRun { outcome: flaky, ..proven_run(entries, Some(first_failed)) };
    let receipt = full_receipt_from_run(&check(), &CheckIndex::new(&[]), &covered(), None, &run, &inputs(Vec::new(), Vec::new())).receipt;
    assert_eq!(
        receipt.flaky,
        vec![
            FailingTest { name: "a::first".into(), place: "tests/a.rs:7".into(), message: "first mismatch".into() },
            FailingTest { name: "a::second".into(), place: String::new(), message: String::new() },
        ]
    );
    assert_eq!(receipt.outcome, Outcome { verdict: Verdict::Flaky, reason: String::new(), exit_code: Some(0) });
    assert_eq!((receipt.tests.passed, receipt.tests.failed, receipt.tests.failures), (3, 0, Vec::new()));
}

/// A row: its name, the check, the package paths given, and the paths code.files names.
type PackageRow<'a> = (&'a str, &'a Check, Option<&'a [String]>, Vec<&'a str>);

#[test]
fn full_receipt_from_run_takes_the_files_over_the_given_package_paths() {
    let file = |path: &str, text: &str| CoverEntry { path: path.into(), content: EntryContent::file(false, text.into()) };
    // The code read before the run, whose manifest of `pa` now names `pc` as well as `pb`.
    let code = CoveredCode {
        entries: vec![
            file("Cargo.lock", "lock"),
            file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
            file("crates/a/Cargo.toml", "[package]\nname = \"pa\"\n[dependencies]\npb = { path = \"../b\" }\npc = { path = \"../c\" }\n"),
            file("crates/a/src/lib.rs", "a"),
            file("crates/b/Cargo.toml", "[package]\nname = \"pb\"\n"),
            file("crates/b/src/lib.rs", "b"),
            file("crates/c/Cargo.toml", "[package]\nname = \"pc\"\n"),
            file("crates/c/src/lib.rs", "c"),
        ],
        hash: "feed".into(),
    };
    let pa = Check {
        runner: Some("cargo".into()),
        ..Check::new("pa".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, Cover::Package(Some("pa".into())))
    };
    let whole = check();
    let given: Vec<String> = ["Cargo.lock", "Cargo.toml", "crates/a", "crates/b"].map(String::from).to_vec();
    let rows: Vec<PackageRow> = vec![
        (
            "a package: the given paths, not the manifest that names pc",
            &pa,
            Some(&given),
            vec!["Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs", "crates/b/Cargo.toml", "crates/b/src/lib.rs"],
        ),
        ("a repository cover with none given: every file", &whole, None, vec![
            "Cargo.lock", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/src/lib.rs", "crates/b/Cargo.toml",
            "crates/b/src/lib.rs", "crates/c/Cargo.toml", "crates/c/src/lib.rs",
        ]),
    ];
    let mut failures = Vec::new();
    for (name, check, package, expected) in rows {
        let inputs = inputs(Vec::new(), Vec::new());
        let receipt = full_receipt_from_run(check, &CheckIndex::new(&[]), &code, package, &proven_run(Vec::new(), None), &inputs).receipt;
        let got: Vec<&str> = receipt.code.files.keys().map(String::as_str).collect();
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
