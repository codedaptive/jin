use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use checks::{read_checks, Check, CheckFile, Cover, Kind};
use receipts::{
    check_definition_hash_with, test_list_hash, CheckPart, CodePart, CoverEntry, DurationWord, Durations, EntryContent,
    FailingTest, LogPart, Number, Outcome, Receipt, RunScope, ScrubContext, TestsPart, TimePart, Verdict,
};
use runners::{CheckRun, CoveredCode, TestEntry, TestOutcome};
use serde_json::{json, Value};

use super::fixture_check::check;
use crate::build_id::this_build;
use super::{definition_json, receipt_from_run, RunInputs};

fn file(path: &str, bytes: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.into()) }
}

fn covered(hash: &str) -> CoveredCode {
    CoveredCode { entries: vec![file("Cargo.lock", "lock"), file("docs/x.md", "x"), file("src/a.rs", "a")], hash: hash.into() }
}

/// Two cargo packages, `store` and `other`, with the lock file at the top and a document under `docs`.
fn two_packages(hash: &str) -> CoveredCode {
    let entries = vec![
        file("Cargo.lock", "lock"),
        file("crates/other/Cargo.toml", "[package]\nname = \"other\"\n"),
        file("crates/other/src/lib.rs", "other"),
        file("crates/store/Cargo.toml", "[package]\nname = \"store\"\n"),
        file("crates/store/src/lib.rs", "store"),
        file("docs/x.md", "x"),
    ];
    CoveredCode { entries, hash: hash.into() }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

fn inputs(scope: RunScope, tools: &[(&str, &str)], log: &[u8]) -> RunInputs {
    RunInputs {
        scope,
        started_ms: 1_700_000_000_000,
        platform: "linux-x86_64".into(),
        machine: "a1b2c3d4e5f6".into(),
        tools: tools.iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect(),
        commit: Some("9f3e".into()),
        clean: Some(true),
        sealed: false,
        earlier_list: Some("1111222233334444".into()),
        replaces: Vec::new(),
        numbers: Vec::new(),
        log: log.to_vec(),
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
    }
}

fn run(outcome: Outcome, entries: Vec<TestEntry>, report: Option<(u64, Option<u64>)>) -> CheckRun {
    CheckRun {
        outcome,
        entries,
        report: report.map(|(wall_ms, cpu_ms)| procio::RunReport {
            outcome: procio::Outcome::Exited { code: 101 },
            wall: Duration::from_millis(wall_ms),
            cpu: cpu_ms.map(Duration::from_millis),
        }),
        code_before: Some("c0de".into()),
        code_after: Some("c1de".into()),
        ..CheckRun::default()
    }
}

fn failing(name: &str, place: &str, message: &str) -> TestEntry {
    TestEntry { place: Some(place.into()), message: Some(message.into()), ..TestEntry::new(name, TestOutcome::Failed) }
}

/// A time the run measured, with its seconds; `None` for one it did not, whose seconds are the 0.0 sealing writes.
type Measure = Option<f64>;

/// The receipt a row expects, with no id: what the fixture check, its covered code and `inputs` give. No row's log
/// holds a cargo `Finished` line, so the build is not observed.
// The base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn expected(check: &Check, code: CodePart, outcome: Outcome, tests: TestsPart, wall: Measure, cpu: Measure, log: LogPart) -> Receipt {
    let word = |time: Measure| if time.is_some() { DurationWord::Measured } else { DurationWord::NotObserved };
    Receipt {
        id: String::new(),
        check: CheckPart {
            id: "unit".into(),
            kind: checks::kind_word(check.kind).into(),
            level: check.level.clone(),
            definition: definition_json(check, &[]),
            definition_hash: check_definition_hash_with(check, &[]),
        },
        code,
        platform: "linux-x86_64".into(),
        tools: BTreeMap::new(),
        machine: "a1b2c3d4e5f6".into(),
        outcome,
        tests,
        selection: "all".into(),
        time: TimePart {
            started_ms: 1_700_000_000_000,
            wall_seconds: wall.unwrap_or(0.0),
            cpu_seconds: cpu.unwrap_or(0.0),
            build_seconds: None,
            load: None,
        },
        durations: Some(Durations { wall: word(wall), cpu: word(cpu), build: DurationWord::NotObserved }),
        log,
        ..Default::default()
    }
}

// The rest keeps this CodePart literal building when CodePart gains a field.
#[allow(clippy::needless_update)]
fn code(before: &str, after: &str, cover: &str, paths: &[&str], files: &[(&str, &str)]) -> CodePart {
    CodePart {
        before: before.into(),
        after: after.into(),
        cover: cover.into(),
        paths: names(paths),
        files: files.iter().map(|(path, digest)| (path.to_string(), digest.to_string())).collect(),
        commit: Some("9f3e".into()),
        clean: Some(true),
        sealed: false,
        ..Default::default()
    }
}

fn no_tests(list: &str) -> TestsPart {
    TestsPart {
        passed: 0,
        failed: 0,
        skipped: 0,
        failures: Vec::new(),
        list: list.into(),
        earlier_list: Some("1111222233334444".into()),
        missing: Vec::new(),
    }
}

// A file's digest is over its git blob id: printf 'file\0%s' "$(printf a | git hash-object --stdin)" | shasum -a 256,
// and the same for `lock` and `x`.
const DIGEST_A: &str = "eba107960c20221724e70f3d7505cb3b5d1ff8374c6e86626fe023838c90517b";
const DIGEST_LOCK: &str = "ec3e7aa35a878cfd7c509de175e6a73963a58de64ff1ab72b577fc5f98158740";
const DIGEST_X: &str = "5f2292d07514e2aedc342587f1b080d7303229cf5e8947738a8ef1d51f835e9e";
// The same over the blob ids of '[package]\nname = "store"\n' and of 'store'.
const DIGEST_STORE_TOML: &str = "47f25783994834edcde3b0934d7ab0326c0b5352dd09f53ed65dbdf5811add00";
const DIGEST_STORE_LIB: &str = "54b91ca50c3c0306d5c4412027f2727664680c8193a39e42927ab4bddd8a3b46";

/// A measure that names one number, `speed`, with a limit: the check `unit` at line 2, column 6 of the top file.
const MEASURE_FILE: &str =
    "[[check]]\nid = \"unit\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { speed = { max = 10 } }\n";

/// A row: its name, the check, the check files it was read from, its covered code, the run, the inputs, the receipt
/// (no id), the test names, the results, and the sealed text's `replaces`, `tests.skipped_names` and `numbers`
/// (`None` where the text has no such key).
type Row<'a> = (&'a str, Check, Vec<CheckFile>, CoveredCode, CheckRun, RunInputs, Receipt, Vec<String>, Value, Added);

type Added = (Option<Value>, Option<Value>, Option<Value>);

#[test]
fn receipt_from_run_records_the_run() {
    let cargo = Check {
        kind: Kind::Test,
        runner: Some("cargo".into()),
        level: Some("unit".into()),
        cover: Cover::Paths(vec!["src".into()]),
        ..check()
    };
    let entries = vec![
        TestEntry::new("t_pass", TestOutcome::Passed),
        failing("password=hunter2", "/repo/src/a.rs:3", "left 1 right 2"),
        TestEntry::new("t_skip", TestOutcome::Skipped),
    ];
    let failed = Outcome { verdict: Verdict::Failed, reason: "1 test failed".into(), exit_code: Some(101) };
    // printf 'password=hunter2' | shasum -a 256: the first 16 hex.
    let scrubbed = names(&["t_pass", "secret-42c842031e73fa74", "t_skip"]);
    let cargo_tests = TestsPart {
        passed: 1,
        failed: 1,
        skipped: 1,
        failures: vec![FailingTest {
            name: "secret-42c842031e73fa74".into(),
            place: "src/a.rs:3".into(),
            message: "left 1 right 2".into(),
        }],
        missing: names(&["t_gone"]),
        ..no_tests(&test_list_hash(&scrubbed))
    };
    let missing = Outcome { verdict: Verdict::NotAvailable, reason: "docker".into(), exit_code: None };
    let not_started = CheckRun { code_before: None, code_after: None, ..run(missing.clone(), Vec::new(), None) };
    let package = Check { cover: Cover::Package(Some("store".into())), runner: Some("cargo".into()), ..check() };
    let proven = Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) };
    let every_file = [("Cargo.lock", DIGEST_LOCK), ("docs/x.md", DIGEST_X), ("src/a.rs", DIGEST_A)];
    let measure_files = vec![CheckFile { path: "jin.toml".into(), text: MEASURE_FILE.into() }];
    let measure = read_checks(&measure_files, &|_| false).checks.into_iter().next().expect("the measure reads");
    let measure_hash = check_definition_hash_with(&measure, &measure_files);
    // The fixture is only worth its rows if its numbers change the hash (Kong #784).
    assert_ne!(measure_hash, check_definition_hash_with(&measure, &[]));
    let measure_definition = definition_json(&measure, &measure_files);
    let measured = |receipt: Receipt| Receipt {
        check: CheckPart {
            definition: measure_definition.clone(),
            definition_hash: measure_hash.clone(),
            ..receipt.check
        },
        ..receipt
    };
    let over = Outcome { verdict: Verdict::Failed, reason: "speed 100 is above its max 10".into(), exit_code: Some(0) };
    let empty_log = || LogPart { chars: 0, hash: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into() };
    let rows: Vec<Row> = vec![
        (
            "a failed cargo run: counts, a scrubbed failure, the gone test, the tool's version scrubbed",
            cargo.clone(),
            Vec::new(),
            covered("feed"),
            CheckRun { missing: names(&["t_gone"]), ..run(failed.clone(), entries, Some((2500, Some(1250)))) },
            inputs(RunScope::Whole, &[("cargo", "cargo 1.80.0 (/home/me/.cargo)")], "h\u{e9}llo\n".as_bytes()),
            Receipt {
                tools: [("cargo".to_string(), "cargo 1.80.0 ([path])".to_string())].into_iter().collect(),
                ..expected(
                    &cargo,
                    code("c0de", "c1de", "declared", &["src"], &[("Cargo.lock", DIGEST_LOCK), ("src/a.rs", DIGEST_A)]),
                    failed,
                    cargo_tests,
                    Some(2.5),
                    Some(1.25),
                    // printf 'h\303\251llo\n' | shasum -a 256: 7 bytes, 6 characters.
                    LogPart { chars: 6, hash: "b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d".into() },
                )
            },
            scrubbed,
            json!([
                { "name": "t_pass", "outcome": "passed", "place": null, "message": null },
                { "name": "password=hunter2", "outcome": "failed", "place": "/repo/src/a.rs:3", "message": "left 1 right 2" },
                { "name": "t_skip", "outcome": "skipped", "place": null, "message": null },
            ]),
            (None, Some(json!(["t_skip"])), None),
        ),
        (
            "a command that never started: the covered hash before and after, no report, an empty log",
            check(),
            Vec::new(),
            covered("feed"),
            not_started.clone(),
            inputs(RunScope::NoCheckFile, &[], b""),
            expected(
                &check(),
                code("feed", "feed", "whole", &[], &every_file),
                missing.clone(),
                no_tests(&test_list_hash(&[])),
                None,
                None,
                empty_log(),
            ),
            Vec::new(),
            json!([]),
            (None, None, None),
        ),
        (
            "a package cover, no hash after the run, no CPU reading, a log that is not UTF-8",
            package.clone(),
            Vec::new(),
            two_packages("feed"),
            CheckRun { code_after: None, ..run(proven.clone(), Vec::new(), Some((1000, None))) },
            RunInputs { replaces: names(&["0123456789abcdef", "fedcba9876543210"]), ..inputs(RunScope::Failed, &[], b"a\xffb") },
            expected(
                &package,
                code(
                    "c0de",
                    "c0de",
                    "package",
                    &[],
                    &[
                        ("Cargo.lock", DIGEST_LOCK),
                        ("crates/store/Cargo.toml", DIGEST_STORE_TOML),
                        ("crates/store/src/lib.rs", DIGEST_STORE_LIB),
                    ],
                ),
                proven,
                no_tests(&test_list_hash(&[])),
                Some(1.0),
                None,
                // printf 'a\377b' | shasum -a 256: the bad byte reads as one character.
                LogPart { chars: 3, hash: "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68".into() },
            ),
            Vec::new(),
            json!([]),
            (Some(json!(["0123456789abcdef", "fedcba9876543210"])), None, None),
        ),
        (
            "a measure past its limit: the numbers it printed in the text, its hash over its check file's numbers",
            measure.clone(),
            measure_files.clone(),
            covered("feed"),
            run(over.clone(), Vec::new(), Some((1000, Some(500)))),
            RunInputs {
                numbers: vec![Number { name: "speed".into(), value: 100.0, unit: "ops".into() }],
                ..inputs(RunScope::Whole, &[], b"speed=100 ops\n")
            },
            measured(expected(
                &measure,
                code("c0de", "c1de", "whole", &[], &every_file),
                over,
                no_tests(&test_list_hash(&[])),
                Some(1.0),
                Some(0.5),
                // printf 'speed=100 ops\n' | shasum -a 256.
                LogPart { chars: 14, hash: "f5c0244d412d11a47f6837b3765e393ddb16680df070ae526e1f27fa7c820b77".into() },
            )),
            Vec::new(),
            json!([]),
            (None, None, Some(json!([{ "name": "speed", "value": 100.0, "unit": "ops" }]))),
        ),
        (
            "a measure that never started: no numbers, its hash still over its check file's numbers (Kong #784)",
            measure.clone(),
            measure_files,
            covered("feed"),
            not_started,
            inputs(RunScope::Whole, &[], b""),
            measured(expected(
                &measure,
                code("feed", "feed", "whole", &[], &every_file),
                missing,
                no_tests(&test_list_hash(&[])),
                None,
                None,
                empty_log(),
            )),
            Vec::new(),
            json!([]),
            (None, None, None),
        ),
    ];
    for (name, check, files, covered, run, inputs, receipt, test_names, results, added) in rows {
        let (scope, log) = (inputs.scope, inputs.log.clone());
        // The package row's paths as `checks::package_cover` resolves `store` in `two_packages`: its folder and the
        // top's lock file.
        let package = matches!(check.cover, Cover::Package(_)).then(|| names(&["Cargo.lock", "crates/store"]));
        let out = receipt_from_run(&check, &files, &covered, package.as_deref(), &run, inputs).expect(name);
        let id = out.sealed.receipt.id.clone();
        assert!(id.len() == 16 && id.chars().all(|c| c.is_ascii_hexdigit()), "{name}: id {id}");
        assert!(out.sealed.text.contains(&format!("\"id\": \"{id}\"")), "{name}: the text holds the id");
        let text: Value = serde_json::from_str(&out.sealed.text).expect(name);
        let skipped = text["tests"].get("skipped_names").cloned();
        assert_eq!((text.get("replaces").cloned(), skipped, text.get("numbers").cloned()), added, "{name}");
        // A receipt with no added part (replaces, skipped names, numbers) has the id `receipt_id` gives its receipt
        // alone, `durations` included, since that part is the receipt's own; any one added part changes it.
        assert_eq!(id == receipts::receipt_id(&out.sealed.receipt), added == (None, None, None), "{name}: id {id}");
        // Made by this build, and signed by it over the id.
        assert!(receipts::signature_valid(&out.sealed.receipt), "{name}: signed by its build");
        let built = Receipt { build: Some(this_build().into()), ..receipt };
        assert_eq!(Receipt { id: String::new(), signature: None, ..out.sealed.receipt }, built, "{name}");
        assert_eq!(out.test_names, test_names, "{name}");
        assert_eq!((out.scope, out.log, out.results), (scope, log, results), "{name}");
    }
}
