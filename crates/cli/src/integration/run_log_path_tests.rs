use std::fs;

use checks::{Check, Cover, Kind};
use receipts::{DurationWord, LogPart};
#[cfg(unix)]
use receipts::Verdict;

use crate::integration::run_verb_support_tests::{cargo_repo, invoke, shared_receipt, PASSING};
use crate::integration::scratch_repo::Scratch;
#[cfg(unix)]
use crate::integration::shell_words::shell_words;
#[cfg(unix)]
use crate::record::RunInputs;
use crate::seam::staged_log_of::staged_log_of;

#[cfg(unix)]
#[test]
fn run_verb_records_a_fifty_megabyte_log() {
    // The destructuring lists every field, so a field added to hold the log's text fails to compile here.
    let _: fn(&RunInputs) -> &receipts::LogPart = |i| {
        let RunInputs {
            scope: _, started_ms: _, platform: _, machine: _, tools: _, commit: _, clean: _, sealed: _,
            earlier_list: _, replaces: _, settles: _, numbers: _, log, build: _, scrub: _, outside: _,
        } = i;
        log
    };
    let _: fn(&receipts::StagedRunOutput) -> &receipts::StagedLog = |o| {
        let receipts::StagedRunOutput { sealed: _, test_names: _, scope: _, staged, results: _ } = o;
        staged
    };
    let _: fn(&receipts::StagedLog) -> &receipts::LogPart = |s| &s.log;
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
    let store = receipts::open_store(&repo.0).unwrap();
    assert_eq!(store.log(&receipt.id).unwrap().unwrap().len(), 52_428_800);
}

#[test]
fn staged_log_of_stages_the_log_or_reports_the_file_error() {
    let repo = Scratch::repo();
    let store = receipts::open_store(&repo.0).unwrap();
    let blocked_repo = Scratch::repo();
    let blocked_store = receipts::open_store(&blocked_repo.0).unwrap();
    let tmp = blocked_repo.0.join(receipts::STORE_DIR).join("tmp");
    fs::remove_dir(&tmp).unwrap();
    fs::write(&tmp, b"blocked").unwrap();
    blocked_repo.write("log", "readable log");
    let check = Check::new("demo".into(), "jin.toml".into(), vec!["true".into()], Kind::Command, Cover::Repository);
    let file = repo.0.join("log");
    fs::write(&file, b"a\xffb").unwrap();
    let rows = [
        ("missing", &store, repo.0.join("missing"), Ok(LogPart { chars: 0, hash: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into() })),
        ("bytes", &store, file, Ok(LogPart { chars: 3, hash: "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68".into() })),
        ("directory", &store, repo.0.clone(), Err("the run's log cannot be read:")),
        ("stage", &blocked_store, blocked_repo.0.join("log"), Err("the run's log cannot be staged into the store:")),
    ];
    let mut failures = Vec::new();
    for (name, store, path, expected) in rows {
        match (staged_log_of(store, &check, &path), expected) {
            (Ok((staged, _)), Ok(log)) if staged.log == log && path.is_file() => {},
            (Err(error), Err(prefix)) if error.starts_with(prefix) => {},
            (actual, expected) => failures.push(format!("{name}: got {actual:?}, expected {expected:?}")),
        }
    }
    assert!(failures.is_empty(), "staged log cases failed: {failures:#?}");
}

#[test]
fn run_verb_records_the_build_time_its_log_shows() {
    let repo = cargo_repo(PASSING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let receipt = shared_receipt(&repo);
    assert_eq!(receipt.durations.as_ref().unwrap().build, DurationWord::Measured);
    let seconds = receipt.time.build_seconds.unwrap();
    let log = receipts::open_store(&repo.0).unwrap().log(&receipt.id).unwrap().unwrap();
    let text = String::from_utf8(log).unwrap();
    let finished = text.lines().find(|line| line.trim_start().starts_with("Finished ")).unwrap();
    let logged_seconds = cargo_time_seconds(finished.rsplit_once(" in ").unwrap().1);
    assert_eq!(Some(seconds), logged_seconds, "{finished}");
}

/// The seconds of a time as cargo's `Finished` line writes it: `4.21s` under a minute, `1m 05s` from 60 seconds on
/// (assumed: no captured output shows it).
fn cargo_time_seconds(time: &str) -> Option<f64> {
    let seconds = |text: &str| text.strip_suffix('s')?.parse::<f64>().ok();
    match time.trim_end().split_once("m ") {
        Some((minutes, rest)) => Some(minutes.parse::<f64>().ok()? * 60.0 + seconds(rest)?),
        None => seconds(time.trim_end()),
    }
}

#[test]
fn cargo_time_seconds_reads_both_of_cargos_forms() {
    let rows = [("4.21s", Some(4.21)), ("1m 05s", Some(65.0)), ("2m 00s", Some(120.0)), ("1m 05", None)];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(time, expected)| cargo_time_seconds(time) != *expected)
        .map(|(time, expected)| format!("{time}: got {:?}, expected {expected:?}", cargo_time_seconds(time)))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
