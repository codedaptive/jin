// codechi:test validation
//! Each case drives the installed command in its own disposable Git repository.

mod fixture;
mod on_path;
mod stand_in;
mod real_ting;
mod scratch_ting;
mod scratch_ting_call;
mod project;
mod report;
mod bounded;
mod settings_file;

use fixture::Repo;
use project::Language::{self, Python, Rust};

// Give each runner its own named test and deadline for the same contract.
macro_rules! both {
    ($name:ident, |$language:ident| $body:block) => {
        mod $name {
            use super::*;

            fn check($language: Language) $body

            #[test]
            fn rust() {
                check(Rust);
            }

            #[test]
            fn python() {
                check(Python);
            }
        }
    };
}

mod selection;
mod file_recording;

mod no_cap;
mod concurrency;
mod graph;
mod identity;
mod runtime;
mod outputs;
mod watch_switch;
mod removal_lines;
mod children;
mod faults;
mod locking;
mod swift;
mod trial;
mod review_k10;
mod trial2;
mod review_k11;
mod trial3;
mod review_k12;
mod review_k12_cargo;
mod review_k13_cargo;
mod review_k12_swift;
mod review_k13;
mod review_k13_pytest;
mod review_k13_swift;

/// Only sandbox-exec opens the profile. An invalid profile stops before applying a sandbox.
#[cfg(target_os = "macos")]
#[test]
fn protected_program_registers_its_own_read() {
    let repo = Python.repo();
    repo.write("profile.sb", "(invalid profile)");
    Python.add(&repo, "profile", "", r#"import subprocess
    result = subprocess.run(['/usr/bin/sandbox-exec', '-f', 'profile.sb', '/usr/bin/true'])
    assert result.returncode > 0"#);
    repo.record(1);
    repo.prove(&[]);
    repo.write("profile.sb", "(another invalid profile)");
    repo.prove(&[&Python.id("profile")]);
}

#[cfg(target_os = "macos")]
#[test]
fn entitled_system_program_runs_untraced_and_is_named_once() {
    let repo = Python.repo();
    Python.add(&repo, "entitled", "", r#"import subprocess
    subprocess.run(['/usr/bin/log', 'help'])"#);
    let out = repo.record(1);
    assert!(out["refusal"].is_null(), "{out}");
    let line = out["findings"].as_array().unwrap().iter()
        .filter_map(|f| f.as_str())
        .find(|f| f.contains("not observed"))
        .unwrap_or_else(|| panic!("no not-observed line: {out}"));
    assert_eq!(line.matches("/usr/bin/log").count(), 1, "{out}");
}

/// A successful system utility reads through stdio, including on a second launch.
#[cfg(target_os = "macos")]
#[test]
fn protected_stdio_read_selects_only_its_reader() {
    let repo = Python.repo();
    repo.write("data.txt", "one\n");
    Python.add(&repo, "other", "", "pass");
    Python.add(&repo, "sed", "", r#"import subprocess
    for _ in range(2):
        assert subprocess.check_output(['/usr/bin/sed', '-n', '1p', 'data.txt']) in (b'one\n', b'two\n')"#);
    repo.record(2);
    repo.write("data.txt", "two\n");
    repo.prove(&[&Python.id("sed")]);
}

#[test]
fn external_edit_leaves_only_the_reader_to_run_between_two_passing_tests() {
    use std::{thread, time::Duration};
    let repo = Python.repo();
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("reading");
    repo.write("input", "before");
    Python.add(&repo, "a", "", "pass");
    Python.add(&repo, "reader", "", &format!(r#"import time
    if open("input").read() == "before":
        open({marker:?}, "x").close()
        for _ in range(500):
            if open("input").read() == "after": break
            time.sleep(.01)
        else: assert False"#));
    Python.add(&repo, "z", "", "pass");
    repo.commit();
    let first = thread::scope(|scope| {
        let running = scope.spawn(|| repo.full(5));
        while !marker.is_file() && !running.is_finished() {
            thread::sleep(Duration::from_millis(10));
        }
        repo.write("input", "after");
        running.join().unwrap()
    });
    assert!(marker.is_file());
    let reader = Python.id("reader");
    assert!(report::stopped(&first, "input changed while", &reader), "{first}");
    assert_eq!(first["ran"], 2, "{first}");
    assert_eq!(first["remaining"], 1);
    let pending = report::test(&first, &reader);
    assert_eq!(pending["outcome"], "unproven");
    assert!(pending["result_id"].is_null(), "{first}");
    let next = repo.full(0);
    assert_eq!(next["ran"], 1, "{next}");
    assert_eq!(next["answered"], 2);
    let retry = report::test(&next, &reader);
    assert_eq!(retry["answered"], false);
    assert_eq!(retry["outcome"], "pass");
    for name in ["a", "z"] {
        let id = Python.id(name);
        assert_eq!(report::test(&first, &id)["outcome"], "pass");
        assert_eq!(report::test(&next, &id)["result_id"], report::test(&first, &id)["result_id"]);
    }
    repo.write("input", "fixed");
    report::counts(&repo.full(0), 1);
    repo.prove(&[]);
}
#[test]
fn ignored_rust_test_runs_only_with_include_ignored() {
    let repo = Rust.repo();
    let config = repo.root.join("jin.toml");
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("{text}\n[[zone]]\nname='suite'\npaths=['suite']\n")).unwrap();
    repo.write("suite/tests/skip.rs", "#[ignore] #[test] fn test_skip() {}");
    let skip = Rust.id("skip");
    let unasked = repo.record(0);
    assert!(!unasked["tests"].to_string().contains(&skip), "{unasked}");
    let asked = repo.json(&["prove", "--include-ignored", "--zone", "suite", "--level", "zut"], 0);
    report::counts(&asked, 1);
    assert_eq!(report::test(&asked, &skip)["outcome"], "pass", "{asked}");
}
mod left_running;
mod trial4;
mod trial5;
mod review_k14;
mod review_k14_swift;
mod dan1;
mod why_cap;
mod why_folder;
mod stale_paths;
