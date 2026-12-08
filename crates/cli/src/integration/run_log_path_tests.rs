use std::fs;
use std::path::PathBuf;

use checks::{Check, Cover, Kind};
use receipts::{DurationWord, Outcome, RunScope, ScrubContext, Verdict};
use runners::{CheckRun, CoveredCode};

use crate::integration::run_verb_support_tests::{invoke, shared_receipt};
use crate::integration::scratch_repo::Scratch;
use crate::integration::shell_words::shell_words;
use crate::record::{full_receipt_from_run, receipt_from_run, run_log, RunInputs};

#[cfg(unix)]
#[test]
fn run_verb_records_a_fifty_megabyte_log() {
    // What a run holds of its log is a path: this binding compiles only while `RunInputs.log` is one, so no run
    // holds the 50 MB below in its inputs.
    let log_of: fn(&RunInputs) -> &std::path::Path = |inputs| &inputs.log;
    let _ = log_of;
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {:?}\n",
        shell_words("head -c 52428800 /dev/zero | tr '\\0' a", "exit 0")
    ));
    repo.commit("large log fixture");
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let receipt = shared_receipt(&repo);
    assert_eq!(receipt.outcome.verdict, Verdict::Proven);
    assert_eq!(receipt.log.chars, 52_428_800);
}

#[test]
fn run_log_reads_bytes_or_reports_the_file_error() {
    let scratch = Scratch::new();
    let file = scratch.0.join("log");
    fs::write(&file, b"a\xffb\n").unwrap();
    let rows = [
        ("missing", scratch.0.join("missing"), Ok(b"".as_slice())),
        ("bytes", file, Ok(b"a\xffb\n".as_slice())),
        ("directory", scratch.0.clone(), Err("the run's log cannot be read:")),
    ];
    let mut failures = Vec::new();
    for (name, path, expected) in rows {
        if std::panic::catch_unwind(|| match expected {
            Ok(bytes) => assert_eq!(run_log(&path).unwrap(), bytes, "{name}"),
            Err(prefix) => assert!(run_log(&path).unwrap_err().starts_with(prefix), "{name}"),
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "run_log cases failed: {failures:?}");
}

#[test]
fn receipt_from_run_records_the_log_in_the_file() {
    let scratch = Scratch::new();
    let check = Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Command, Cover::Repository);
    let covered = CoveredCode { entries: Vec::new(), hash: "feed".into() };
    let run = CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        code_before: Some("c0de".into()), code_after: Some("c0de".into()), ..CheckRun::default()
    };
    let rows: [(&str, Option<&[u8]>, u64, &str); 3] = [
        ("invalid UTF-8", Some(b"a\xffb"), 3, "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68"),
        ("Unicode", Some("h\u{e9}llo\n".as_bytes()), 6, "b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d"),
        ("missing", None, 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
    ];
    let mut failures = Vec::new();
    for (name, bytes, chars, hash) in rows {
        let path = scratch.0.join(name);
        if let Some(bytes) = bytes {
            fs::write(&path, bytes).unwrap();
        }
        let inputs = RunInputs {
            scope: RunScope::Whole, started_ms: 1_700_000_000_000, platform: "linux-x86_64".into(),
            machine: "a1b2c3d4e5f6".into(), tools: Default::default(), commit: Some("9f3e".into()),
            clean: Some(true), sealed: false, earlier_list: None, replaces: Vec::new(), settles: Vec::new(), numbers: Vec::new(),
            log: path,
            scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
        };
        if std::panic::catch_unwind(|| {
            let out = receipt_from_run(&check, &[], &covered, None, &run, inputs).unwrap();
            assert_eq!(out.sealed.receipt.log.chars, chars, "{name}: chars");
            assert_eq!(out.sealed.receipt.log.hash, hash, "{name}: hash");
            assert_eq!(out.log, bytes.unwrap_or_default(), "{name}: bytes");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "receipt_from_run cases failed: {failures:?}");
}

#[test]
fn full_receipt_from_run_records_the_build_time_the_log_shows() {
    let scratch = Scratch::new();
    let mut cargo = Check::new("unit".into(), "jin.toml".into(), vec!["cargo".into(), "test".into()], Kind::Test, Cover::Repository);
    cargo.runner = Some("cargo".into());
    let command = Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Command, Cover::Repository);
    let finished = |seconds: &str| format!("    Finished `test` profile [unoptimized + debuginfo] target(s) in {seconds}\n");
    let rows: Vec<(&str, &Check, String, Option<f64>, DurationWord)> = vec![
        ("cargo Finished", &cargo, finished("0.52s"), Some(0.52), DurationWord::Measured),
        ("cargo run and rerun", &cargo, format!("{}test a ... FAILED\n{}", finished("0.25s"), finished("1.5s")), Some(1.75), DurationWord::Measured),
        ("cargo without Finished", &cargo, "error: could not compile\n".into(), None, DurationWord::NotObserved),
        ("command with Finished", &command, finished("0.52s"), None, DurationWord::NotObserved),
    ];
    let covered = CoveredCode { entries: Vec::new(), hash: "feed".into() };
    let run = CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        code_before: Some("c0de".into()), code_after: Some("c0de".into()), ..CheckRun::default()
    };
    let mut failures = Vec::new();
    for (name, check, log, seconds, word) in rows {
        let path = scratch.0.join("log");
        fs::write(&path, log).unwrap();
        let inputs = RunInputs {
            scope: RunScope::Whole, started_ms: 1_700_000_000_000, platform: "linux-x86_64".into(),
            machine: "a1b2c3d4e5f6".into(), tools: Default::default(), commit: Some("9f3e".into()),
            clean: Some(true), sealed: false, earlier_list: None, replaces: Vec::new(), settles: Vec::new(), numbers: Vec::new(),
            log: path,
            scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
        };
        let receipt = full_receipt_from_run(check, &[], &covered, None, &run, &inputs).receipt;
        let got = (receipt.time.build_seconds, receipt.durations.map(|durations| durations.build));
        if got != (seconds, Some(word)) {
            failures.push(format!("{name}: got {got:?}, want {:?}", (seconds, Some(word))));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
