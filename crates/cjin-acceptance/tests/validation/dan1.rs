// codechi:test validation
//! Dan trial 1 (TRIAL-DAN-1.md), ruling 91: the selected tests of one test file run in one process for every runner,
//! under `--within` too, and a stopped run still makes progress and leaves nothing running (rulings 87 and 88).

use super::bounded::bounded;
#[cfg(unix)]
use super::left_running::left_running;
use super::report::{stopped, test};
use super::*;
use serde_json::Value;
use std::io::Write;
use std::time::Duration;

const ATTEMPTS: usize = 8;

fn late_tests(line: &str) -> Option<Vec<&str>> {
    let word = |text: &str| !text.is_empty() && !text.contains(char::is_whitespace);
    let (lead, rest) = line.split_once("the system’s reports of changes during ")?;
    let (name, left) = rest.split_once(" came late (past 5 seconds); not kept, ")?;
    let opens = match name.strip_prefix("Listing ") {
        Some(root) => word(root) && (lead.is_empty() || lead.strip_suffix(": ").is_some_and(word)),
        None => word(name) && lead.is_empty(),
    };
    if !opens {
        return None;
    }
    if left == "how many tests are left is not yet known" {
        return Some(Vec::new());
    }
    let tests: Vec<&str> = left.strip_prefix("left to run: ")?.split(", ").collect();
    tests.iter().all(|test| word(test)).then_some(tests)
}

fn came_late(report: &Value, exit: i32) -> bool {
    let line = report["work_stopped"].as_str().and_then(|line| line.strip_suffix(". Repeat the same command."));
    exit == 5 && line.and_then(late_tests).is_some()
}

struct Tally {
    phase: &'static str,
    first: bool,
    late: usize,
}

impl Drop for Tally {
    fn drop(&mut self) {
        let thread = std::thread::current();
        let case = thread.name().unwrap_or("r91");
        let Tally { phase, first, late } = self;
        let end = if std::thread::panicking() { "a failure" } else { "finishing" };
        let _ = writeln!(std::io::stderr(), "{case} {phase}: {late} attempts ended exit 5 came-late before {end}; first attempt came late: {first}");
    }
}

fn finished(phase: &'static str, mut call: impl FnMut() -> (Value, i32)) -> (Value, i32) {
    let mut tally = Tally { phase, first: false, late: 0 };
    loop {
        let (report, exit) = call();
        if !came_late(&report, exit) {
            return (report, exit);
        }
        tally.first = true;
        tally.late += 1;
        assert!(tally.late < ATTEMPTS, "{phase}: still late after {ATTEMPTS} attempts: {}", report["work_stopped"]);
    }
}

fn recorded(repo: &Repo, count: u64) {
    repo.commit();
    let mut ran = 0;
    let (report, exit) = finished("record", || {
        let out = repo.cjin(&["prove", "--level", "zut", "--full", "--because", "the fixture asks", "--json"]).output().unwrap();
        let report: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
        let exit = out.status.code().unwrap_or(-1);
        assert_eq!(report["exit"], exit, "{report}");
        ran += report["ran"].as_u64().unwrap();
        (report, exit)
    });
    assert_eq!(exit, 0, "{report}");
    assert_eq!(ran, count, "{report}");
    assert_eq!(report["remaining"], 0, "{report}");
}

fn tidy_call(repo: &Repo, within: &str, most: Duration) -> (Value, i32) {
    let (report, exit, took) = bounded(repo, within);
    #[cfg(unix)]
    let left = left_running(repo);
    #[cfg(unix)]
    assert!(left.is_empty(), "processes the stopped run started outlived cjin: {left:?}: {report}");
    assert!(took < most, "the call took {took:?}: {report}");
    (report, exit)
}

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

fn id(n: usize) -> String {
    format!("test_{}", (b'a' + n as u8) as char)
}

fn case(lang: Language, name: &str, n: usize) -> String {
    match lang {
        Rust => format!("rs:suite/test/{name}::{}", id(n)),
        Python => format!("py:suite/test_{name}.py::{}", id(n)),
    }
}

fn runs(report: &serde_json::Value) -> usize {
    let findings = report["findings"].to_string();
    let at = findings.find(" test runs started").unwrap_or_else(|| panic!("no count of runs: {report}"));
    findings[..at].rsplit(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap()
}

fn first_ran<'a>(late: &'a [Value], last: &'a Value, id: &str) -> &'a Value {
    let row = test(last, id);
    if row["answered"] != true {
        return row;
    }
    late.iter()
        .filter_map(|report| report["tests"].as_array())
        .flatten()
        .find(|old| old["test"] == id && old["answered"] == false && old["outcome"] == row["outcome"] && old.get("not_kept").is_none())
        .unwrap_or_else(|| panic!("{id} was answered with no earlier kept run: {last}"))
}

const FAST: (&str, &str) = ("", "pass");

both!(r91_a_files_tests_run_in_one_process_and_a_slow_one_is_its_error, |lang| {
    let repo = lang.repo();
    lang.value(&repo, 1);
    tests(lang, &repo, "many", &[FAST; 5]);
    tests(lang, &repo, "slow", &[FAST; 3]);
    if let Rust = lang {
        repo.test_limit("3s");
    }
    recorded(&repo, 8);
    tests(lang, &repo, "many", &[("let _ = 1;", "pass"); 5]);
    tests(lang, &repo, "slow", &[("std::thread::sleep(std::time::Duration::from_secs(5));", "pass"), ("std::thread::sleep(std::time::Duration::from_secs(5));", "time.sleep(45)"), FAST]);
    lang.value(&repo, 2);
    let mut tries = Vec::new();
    let (one, exit) = finished("proof", || {
        let (report, exit) = tidy_call(&repo, "150s", Duration::from_secs(120));
        tries.push(report.clone());
        (report, exit)
    });
    assert_eq!(exit, 1, "{one}");
    tries.pop();
    let id = case(lang, "slow", 1);
    assert_eq!(test(&one, &id)["outcome"], "error", "{one}");
    let slow = first_ran(&tries, &one, &id);
    assert!(slow.to_string().contains("limit on one test"), "{one}");
    if let Rust = lang {
        assert_eq!(slow["reason"], "limit", "{one}");
        assert!(slow["why"].to_string().contains("past the 3 s limit on one test"), "{one}");
        assert!(slow["seconds"].as_f64().is_some_and(|s| s >= 3.0), "the slow test was not timed alone: {one}");
    }
    let unkept: Vec<&str> = match lang {
        Rust => Vec::new(),
        Python => {
            assert!(one["work_stopped"].is_null(), "{one}");
            assert!(!one.to_string().contains("Repeat the same command."), "{one}");
            let stop = one["stop_line"].as_str().unwrap_or_else(|| panic!("no stop line: {one}"));
            assert!(stop.contains(&id) && stop.contains(" error ") && !stop.contains("came late"), "{one}");
            one["findings"].as_array().unwrap().iter()
                .filter_map(|finding| late_tests(finding.as_str()?.strip_suffix('.')?))
                .flatten()
                .collect()
        }
    };
    let launches = match lang {
        Rust => 4,
        Python => 3,
    };
    let cases = (0..5).map(|n| ("many", n)).chain((0..3).map(|n| ("slow", n)));
    let kept = cases.filter(|(file, n)| test(&one, &case(lang, file, *n))["answered"] == true).count();
    if kept == 0 {
        assert_eq!(runs(&one), launches,
            "SPEC 10.6: one run per file; a stopped run's clear results stand and its unclear tests run alone: {one}");
    } else {
        let none_started = kept == 8 && !one["findings"].to_string().contains(" test runs started");
        let started = if none_started { 0 } else { runs(&one) };
        assert!(started <= launches, "SPEC 10.6: {kept} results were kept, yet more runs started: {one}");
    }
    for (file, n) in (0..5).map(|n| ("many", n)).chain([("slow", 0), ("slow", 2)]) {
        let id = case(lang, file, n);
        if unkept.contains(&id.as_str()) {
            let row = test(&one, &id);
            assert_eq!(row["outcome"], "unproven", "{file} {n}: {one}");
            assert_eq!(row["answered"], false, "{file} {n}: {one}");
            assert_eq!(row.get("result_id"), Some(&Value::Null), "{file} {n}: {one}");
            assert_eq!(row.get("seconds"), Some(&Value::Null), "{file} {n}: {one}");
            continue;
        }
        assert_eq!(test(&one, &id)["outcome"], "pass", "{file} {n}: {one}");
        let row = first_ran(&tries, &one, &id);
        match lang {
            Rust if (file, n) == ("slow", 2) => assert!(row["seconds"].is_number(),
                "SPEC 10.6: a test run alone has its own time, {file} {n}: {one}"),
            Rust => assert!(matches!(row.get("seconds"), Some(serde_json::Value::Null)),
                "SPEC 10.6: Cargo seconds must be present and null for {file} {n}: {one}"),
            Python => assert!(row.get("seconds").is_some_and(serde_json::Value::is_number),
                "SPEC 10.6: pytest seconds must be present and numeric for {file} {n}: {one}"),
        }
    }
    if unkept.is_empty() {
        let (two, exit) = finished("stored", || {
            let (two, exit, _) = bounded(&repo, "150s");
            (two, exit)
        });
        assert_eq!(exit, 1, "the stored error decides the exit: {two}");
        assert_eq!(test(&two, &case(lang, "slow", 1))["answered"], true, "the stored error was launched again: {two}");
        assert_eq!(two["ran"], 0, "{two}");
    } else {
        let stored = test(&one, &id)["result_id"].as_str().unwrap_or_else(|| panic!("the error was not stored: {one}"));
        let shown = repo.text(&["show", stored], 0);
        assert!(!shown.starts_with("the record ") && !shown.contains(" is a skip of "), "{shown}");
        assert!(shown.contains("limit on one test"), "{shown}");
    }
});

both!(r91_a_file_run_the_bound_stops_keeps_what_ended, |lang| {
    let repo = lang.repo();
    lang.value(&repo, 1);
    tests(lang, &repo, "steps", &[FAST; 10]);
    recorded(&repo, 10);
    tests(lang, &repo, "steps", &[("std::thread::sleep(std::time::Duration::from_secs(5));", "time.sleep(5)"); 10]);
    lang.value(&repo, 2);
    let (mut ran, mut call) = (0, 0);
    let mut tally = Tally { phase: "bound", first: false, late: 0 };
    while call < 6 {
        let (report, exit) = tidy_call(&repo, "40s", Duration::from_secs(55));
        let now = report["ran"].as_u64().unwrap() as usize;
        ran += now;
        if came_late(&report, exit) {
            tally.first |= call + tally.late == 0;
            tally.late += 1;
            assert!(tally.late < ATTEMPTS,"bound: still late after {ATTEMPTS} attempts: {}", report["work_stopped"]);
            continue;
        }
        call += 1;
        assert!(exit == 0 || exit == 5 && stopped(&report, "the bound passed", ""), "call {call}: exit {exit}: {report}");
        assert!(now > 0, "call {call} kept nothing: {report}");
        assert_eq!(runs(&report), 1, "call {call} did not launch the file once: {report}");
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
