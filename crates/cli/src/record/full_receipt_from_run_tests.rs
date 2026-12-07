use std::path::PathBuf;

use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, DurationWord, EntryContent, FailingTest, Number, Outcome, RunScope, ScrubContext, Verdict};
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
        numbers,
        log: b"speed=100 ops\n".to_vec(),
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
    }
}

#[test]
fn full_receipt_from_run_carries_the_numbers_and_replaces_and_no_reproduces() {
    let speed = Number { name: "speed".into(), value: 100.0, unit: "ops".into() };
    let inputs = inputs(vec!["0123456789abcdef".into()], vec![speed.clone()]);
    let full = full_receipt_from_run(&check(), &[], &covered(), None, &proven_run(Vec::new(), None), &inputs);
    assert_eq!(
        (full.numbers, full.replaces, full.reproduces, full.receipt.id),
        (vec![speed], vec!["0123456789abcdef".to_string()], None, String::new())
    );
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
    let receipt = full_receipt_from_run(&check(), &[], &covered(), None, &run, &inputs(Vec::new(), Vec::new())).receipt;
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

#[test]
fn full_receipt_from_run_records_the_build_time_the_log_shows() {
    let mut cargo = Check::new("unit".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, Cover::Repository);
    cargo.runner = Some("cargo".into());
    let command = check();
    let finished = |seconds: &str| format!("    Finished `test` profile [unoptimized + debuginfo] target(s) in {seconds}\n");
    let rows: Vec<(&str, &Check, String, Option<f64>, DurationWord)> = vec![
        ("a cargo test check whose log has one Finished line", &cargo, finished("0.52s"), Some(0.52), DurationWord::Measured),
        (
            "a cargo test check whose log has a Finished line for the run and one for the rerun",
            &cargo,
            format!("{}test a ... FAILED\n{}", finished("0.25s"), finished("1.5s")),
            Some(1.75),
            DurationWord::Measured,
        ),
        ("a cargo test check whose log has no Finished line", &cargo, "error: could not compile\n".into(), None, DurationWord::NotObserved),
        ("a command check whose log has a Finished line", &command, finished("0.52s"), None, DurationWord::NotObserved),
    ];
    let mut failures = Vec::new();
    for (name, check, log, seconds, word) in rows {
        let inputs = RunInputs { log: log.into_bytes(), ..inputs(Vec::new(), Vec::new()) };
        let receipt = full_receipt_from_run(check, &[], &covered(), None, &proven_run(Vec::new(), None), &inputs).receipt;
        let got = (receipt.time.build_seconds, receipt.durations.map(|durations| durations.build));
        if got != (seconds, Some(word)) {
            failures.push(format!("{name}: got {got:?}, want {:?}", (seconds, Some(word))));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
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
        let receipt = full_receipt_from_run(check, &[], &code, package, &proven_run(Vec::new(), None), &inputs).receipt;
        let got: Vec<&str> = receipt.code.files.keys().map(String::as_str).collect();
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
