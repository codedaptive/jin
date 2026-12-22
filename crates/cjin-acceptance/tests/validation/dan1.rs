// codechi:test validation
//! Dan trial 1 (TRIAL-DAN-1.md), ruling 91: the selected tests of one test file run in one process for every runner,
//! under `--within` too, and a stopped run still makes progress and leaves nothing running (rulings 87 and 88).

use super::report::test;
use super::*;
use std::time::{Duration, Instant};

/// A test file `name` of `lang` with one test per body, each using the production value; `rust` and `python` give each
/// test's body, `{n}` standing for its place.
fn tests(lang: Language, repo: &Repo, name: &str, bodies: &[(&str, &str)]) {
    match lang {
        Rust => {
            let each: String = bodies.iter().enumerate()
                .map(|(n, (rust, _))| format!("\n#[test]\nfn {}() {{ {} assert!(VALUE > 0); }}\n", id(n), rust.replace("{n}", &n.to_string())))
                .collect();
            repo.write(&format!("suite/tests/{name}.rs"), &format!("include!(\"../src/value.rs\");\n{each}"));
        }
        Python => {
            let each: String = bodies.iter().enumerate()
                .map(|(n, (_, python))| format!("\n\ndef {}():\n    {}\n    assert VALUE > 0\n", id(n), python.replace("{n}", &n.to_string())))
                .collect();
            repo.write(&format!("suite/test_{name}.py"), &format!("import time\nfrom value import VALUE\n{each}"));
        }
    }
}

/// The name of the test at place `n` of a file.
fn id(n: usize) -> String {
    format!("test_{}", (b'a' + n as u8) as char)
}

/// The id of test `n` of file `name`.
fn case(lang: Language, name: &str, n: usize) -> String {
    match lang {
        Rust => format!("rs:suite/test/{name}::{}", id(n)),
        Python => format!("py:suite/test_{name}.py::{}", id(n)),
    }
}

/// One `prove --level zut --within <within> --json`: its report, exit and how long it took.
fn bounded(repo: &Repo, within: &str) -> (serde_json::Value, i32, Duration) {
    let started = Instant::now();
    let out = repo.cjin(&["prove", "--level", "zut", "--within", within, "--json"]).output().unwrap();
    let took = started.elapsed();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let report = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}{}", String::from_utf8_lossy(&out.stderr)));
    (report, out.status.code().unwrap_or(-1), took)
}

/// How many test runs the call says it started.
fn runs(report: &serde_json::Value) -> usize {
    let findings = report["findings"].to_string();
    let at = findings.find(" test runs started").unwrap_or_else(|| panic!("no count of runs: {report}"));
    findings[..at].rsplit(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap()
}

/// The processes still running whose command line names the fixture's folder; each is ended, so a failing case leaves
/// nothing behind.
fn left_running(repo: &Repo) -> Vec<String> {
    let home = repo.root.parent().unwrap().display().to_string();
    let out = std::process::Command::new("ps").args(["-A", "-o", "pid=,command="]).output().unwrap();
    let left: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains(&home) && !l.contains("ccting")).map(String::from).collect();
    for line in &left {
        if let Some(pid) = line.split_whitespace().next() {
            let _ = std::process::Command::new("kill").args(["-9", pid]).status();
        }
    }
    left
}

const FAST: (&str, &str) = ("", "pass");

// After a full run of fast versions, edited test files: a file of five fast tests runs in one process; in a file of three whose second passes its own 30 s limit, the
// first is kept, the second is stored as its error and the third runs again alone: three runs in all, where Dan's
// trial ran eight. Nothing is left running, and the next call launches nothing.
both!(r91_a_files_tests_run_in_one_process_and_a_slow_one_is_its_error, |lang| {
    let repo = lang.repo();
    lang.value(&repo, 1);
    tests(lang, &repo, "many", &[FAST; 5]);
    tests(lang, &repo, "slow", &[FAST; 3]);
    repo.record(8);
    tests(lang, &repo, "many", &[("let _ = 1;", "pass"); 5]);
    tests(lang, &repo, "slow", &[FAST, ("std::thread::sleep(std::time::Duration::from_secs(45));", "time.sleep(45)"), FAST]);
    lang.value(&repo, 2);
    let (one, exit, took) = bounded(&repo, "150s");
    let left = left_running(&repo);
    assert!(left.is_empty(), "processes the stopped test started outlived cjin: {left:?}");
    assert_eq!(exit, 1, "{one}");
    assert!(took < Duration::from_secs(120), "the call took {took:?}: {one}");
    let slow = test(&one, &case(lang, "slow", 1));
    assert_eq!(slow["outcome"], "error", "{one}");
    assert!(slow.to_string().contains("limit on one test"), "{one}");
    for (file, n) in [("many", 0), ("many", 4), ("slow", 0), ("slow", 2)] {
        assert_eq!(test(&one, &case(lang, file, n))["outcome"], "pass", "{file} {n}: {one}");
    }
    assert_eq!(runs(&one), 3, "each file's tests did not run in one process: {one}");
    let (two, _, _) = bounded(&repo, "150s");
    assert_eq!(test(&two, &case(lang, "slow", 1))["answered"], true, "the stored error was launched again: {two}");
    assert_eq!(two["ran"], 0, "{two}");
});

// After a full run of fast versions, a file of ten tests of 5 s each, whose run the bound stops: each call launches the file once, keeps every test that
// ended, and the calls together run each test once, with nothing left running.
both!(r91_a_file_run_the_bound_stops_keeps_what_ended, |lang| {
    let repo = lang.repo();
    lang.value(&repo, 1);
    tests(lang, &repo, "steps", &[FAST; 10]);
    repo.record(10);
    tests(lang, &repo, "steps", &[("std::thread::sleep(std::time::Duration::from_secs(5));", "time.sleep(5)"); 10]);
    lang.value(&repo, 2);
    let mut ran = 0;
    for call in 1..=6 {
        let (report, exit, took) = bounded(&repo, "40s");
        let left = left_running(&repo);
        assert!(left.is_empty(), "call {call}: processes the stopped run started outlived cjin: {left:?}");
        assert!(took < Duration::from_secs(55), "call {call} took {took:?} under a 40 s bound: {report}");
        assert!([0, 5].contains(&exit), "call {call}: exit {exit}: {report}");
        let now = report["ran"].as_u64().unwrap() as usize;
        assert!(now > 0, "call {call} kept nothing: {report}");
        assert_eq!(runs(&report), 1, "call {call} did not launch the file once: {report}");
        ran += now;
        if exit == 0 {
            assert!(call > 1, "the bound never stopped the file's run: {report}");
            assert_eq!(ran, 10, "{report}");
            return;
        }
    }
    panic!("six calls did not finish ten tests of 5 s under a 40 s bound");
});

/// Dan's `v2/tests/test_deck_web_server.py`: a test with subtests is proved, each subtest's pass being no phase of its
/// own; a failing subtest fails its test. Before k18 such a test was "unknown", even run alone, and refused.
#[test]
fn a_test_with_subtests_is_proved_and_a_failing_subtest_fails_it() {
    let repo = Python.repo();
    repo.write("suite/test_parts.py", "import unittest\n\n\nclass Parts(unittest.TestCase):\n    def test_all(self):\n        \
        for n in range(3):\n            with self.subTest(n=n):\n                self.assertGreaterEqual(n, 0)\n\n    \
        def test_one_bad(self):\n        for n in range(3):\n            with self.subTest(n=n):\n                self.assertLess(n, 2)\n");
    repo.commit();
    let report = repo.full(1);
    assert_eq!(test(&report, "py:suite/test_parts.py::Parts::test_all")["outcome"], "pass", "{report}");
    assert_eq!(test(&report, "py:suite/test_parts.py::Parts::test_one_bad")["outcome"], "fail", "{report}");
    assert!(report["refusal"].is_null(), "{report}");
}

/// Ruling 92: `prove` right after an edit, with no `ccting sync` between, as an agent does: Jin asks Ting to catch up
/// and proves, never refusing for a file Ting has not caught up with yet. On k17 Dan's trial was refused ("stale: 1
/// file pending") each time the proof came within a second of the edit.
#[test]
fn r92_a_proof_right_after_an_edit_waits_for_ting_instead_of_refusing() {
    let repo = Python.sample();
    repo.record(1);
    for value in 2..5 {
        Python.value(&repo, value);
        let out = repo.cjin_as_is(&["prove", "--level", "zut", "--json"]).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let said = format!("{text}{}", String::from_utf8_lossy(&out.stderr));
        assert!(!said.contains("cannot be used"), "edit {value}: {said}");
        assert_eq!(out.status.code(), Some(0), "edit {value}: {said}");
        let report: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {said}"));
        assert_eq!(test(&report, &Python.id("one"))["answered"], false, "edit {value}: {report}");
    }
}
