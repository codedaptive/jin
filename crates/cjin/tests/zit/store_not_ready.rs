// codechi:test zit
#![cfg(unix)]
use crate::build_failure;

use cjin_store::{Observations, SavedRun};
use crate::interpreter::interpreter;
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::{Command, Output}};

const FAULT: &str = "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
const STDERR_FAULT: &str = "cjin: tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first";
const NOT_KEPT: &str = "finding: store not ready, results not kept: save_runs: database error: backend error: no such table: observations";
const UNCLOSED: &str = "finding: call not closed: store unusable for this call: save_runs: database error: backend error: no such table: observations";

fn assert_close_before_not_kept(stdout: &str, unclosed: &str, not_kept: &str) {
    let findings: Vec<_> = stdout.lines().filter(|line| line.starts_with("finding: ")).collect();
    let positions = (findings.iter().position(|line| *line == unclosed), findings.iter().position(|line| *line == not_kept));
    assert!(matches!(positions, (Some(close), Some(not_kept)) if close < not_kept), "{stdout}");
}

#[test]
fn build_failure_precedes_failed_save_stop() {
    let fixture = build_failure::BuildFailure::new();
    let output = fixture.run(true, &["--full", "--because", "repair the build"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.contains("Cargo build failed") && stdout.contains("fixture build failed"), "{stdout}\n{stderr}");
    let not_kept = stdout.find("finding: store not ready, results not kept: save_invocation: database error: backend error: no such table: invocations");
    let stop = stdout.rfind("Cargo build failed");
    assert!(matches!((not_kept, stop), (Some(a), Some(b)) if a < b), "{stdout}\n{stderr}");
    assert!(stdout.lines().rfind(|line| line.starts_with("finding: ")).is_some_and(|line| line.contains("fixture build failed")), "{stdout}\n{stderr}");
}

struct Fixture {
    repo: tempfile::TempDir,
    state: scratch_procs::StateTemp,
    store: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let repo = tempfile::tempdir().unwrap();
        let state = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
        let top = repo.path();
        fs::create_dir_all(top.join("z")).unwrap();
        fs::create_dir(state.path().join("home")).unwrap();
        let python = interpreter();
        fs::write(top.join("jin.toml"), format!(
            "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&python).unwrap()
        )).unwrap();
        fs::write(top.join("z/__init__.py"), "").unwrap();
        fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
        let ting = state.path().join("ccting");
        fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[{"path":"z/test_a.py","level":"zut"},{"path":"z/test_b.py","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/test_a.py","z/test_b.py"],"testLevels":{"z/test_a.py":"zut","z/test_b.py":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
        fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(Command::new("git").current_dir(top).args(["init", "-q", "-b", "main"]).status().unwrap().success());
        for args in [&["add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"]] {
            assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
        }
        let id = cjin_repo_git::open_repo(top).unwrap().id.expect("fixture repository has a commit");
        let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
        let store = cjin_store_db::store_path(state.path(), name);
        drop(cjin_store_db::open_store(state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap());
        Self { repo, state, store }
    }

    fn write_test(&self, name: &str, body: &str) {
        fs::write(self.repo.path().join(format!("z/test_{name}.py")), format!("# codechi:test zut\n{body}\n")).unwrap();
    }

    fn commit(&self) {
        for args in [&["add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(self.repo.path()).args(args).status().unwrap().success());
        }
    }

    fn prove(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(self.repo.path()).env_remove("CJIN_CONFIG")
            .env("CJIN_STATE_DIR", self.state.path()).env("HOME", self.state.path().join("home"))
            .env("CCTING_STATE_DIR", self.state.path().join("ting")).env("CCTING_DAEMON_RETRY_MS", "0")
            .env("CJIN_CCTING", self.state.path().join("ccting"))
            .args(["prove", "--level", "zut"]).args(args).output().unwrap()
    }

    fn damage(&self, marker: &str, wait_for: Option<&str>) -> String {
        let wait = wait_for.map_or(String::new(), |name| format!(
            "    while not os.path.exists({:?}):\n        time.sleep(0.05)\n", self.state.path().join(name).to_str().unwrap()
        ));
        format!("import os, sqlite3, time\ndef test_a():\n{wait}    con = sqlite3.connect({:?})\n    con.execute('DROP TABLE observations')\n    con.commit()\n    con.close()\n    open({:?}, 'w').write('done')\n", self.store.to_str().unwrap(), self.state.path().join(marker).to_str().unwrap())
    }
}

macro_rules! before_launch {
    ($name:ident, $args:expr) => {
        #[test]
        fn $name() {
            let f = Fixture::new();
            let marker = f.state.path().join("launched");
            f.write_test("a", &format!("def test_a():\n    open({:?}, 'w').write('started')", marker.to_str().unwrap()));
            f.commit();
            let conn = rusqlite::Connection::open(&f.store).unwrap();
            let version: i64 = conn.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id = 'ccjin'", [], |row| row.get(0)).unwrap();
            assert_eq!(conn.execute("UPDATE _storagekit_migrations SET version = version + 1 WHERE kit_id = 'ccjin'", []).unwrap(), 1);
            drop(conn);
            let before = fs::read(&f.store).unwrap();
            let out = f.prove($args);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(4), "stdout={} stderr={stderr}", String::from_utf8_lossy(&out.stdout));
            let expected = format!("store not ready, nothing run: the database {} has schema {}, newer than this program's {version}; install the newer program", f.store.display(), version + 1);
            assert_eq!(stderr.lines().next(), Some(expected.as_str()), "{stderr}");
            assert_eq!(stderr.lines().last(), Some(STDERR_FAULT), "{stderr}");
            assert!(!marker.exists());
            assert_eq!(fs::read(&f.store).unwrap(), before);
        }
    };
}

before_launch!(newer_store_runs_nothing, &[]);
before_launch!(newer_store_runs_nothing_even_for_full, &["--full", "--because", "x"]);

#[test]
fn failed_forget_write_leaves_observations_unchanged() {
    let f = Fixture::new();
    f.write_test("a", "def test_a():\n    pass");
    f.commit();
    let id = cjin_repo_git::open_repo(f.repo.path()).unwrap().id.expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(f.state.path(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let test = "py:z/test_a.py::test_a";
    let result = db.save_run(&SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "error", reason: None, output: "", caller: "test", group: None,
    }).unwrap();
    let before = db.observations_of(&[test.to_string()]).unwrap();
    let rows: Vec<_> = before[&(test.to_string(), "k".to_string())].iter().map(|record| match record {
        cjin_store::Recorded::Read(row) => row,
        cjin_store::Recorded::Damaged(_) => panic!("{before:?}"),
    }).collect();
    assert_eq!(rows[0].id, result);
    drop(db);
    rusqlite::Connection::open(&f.store).unwrap().execute(
        "CREATE TRIGGER refuse_forget BEFORE INSERT ON findings BEGIN SELECT RAISE(ABORT, 'refused by the row'); END;", [],
    ).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cjin"))
        .current_dir(f.repo.path()).env_remove("CJIN_CONFIG")
        .env("CJIN_STATE_DIR", f.state.path()).env("HOME", f.state.path().join("home"))
        .env("CCTING_STATE_DIR", f.state.path().join("ting")).env("CCTING_DAEMON_RETRY_MS", "0")
        .env("CJIN_CCTING", f.state.path().join("ccting"))
        .args(["forget", test, "--because", "x"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    assert!(stderr.lines().any(|line| line == "store not ready, nothing forgotten: forget_test: database error: backend error: refused by the row"), "{stderr}");
    assert_eq!(stderr.lines().last(), Some(STDERR_FAULT), "{stderr}");
    let db = cjin_store_db::open_store(f.state.path(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let observations = db.observations_of(&[test.to_string()]).unwrap();
    let rows: Vec<_> = observations[&(test.to_string(), "k".to_string())].iter().map(|record| match record {
        cjin_store::Recorded::Read(row) => row,
        cjin_store::Recorded::Damaged(_) => panic!("{observations:?}"),
    }).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, result);
    assert_eq!(rows[0].outcome, "error");
}

#[test]
fn failed_save_stops_later_launches_and_keeps_no_receipt() {
    let f = Fixture::new();
    f.write_test("a", &f.damage("first", None));
    let second = f.state.path().join("second");
    f.write_test("b", &format!("def test_b():\n    open({:?}, 'w').write('started')", second.to_str().unwrap()));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "1"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(f.state.path().join("first").exists(), "stdout={stdout}\nstderr={stderr}");
    assert!(!second.exists(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    let findings: Vec<_> = stdout.lines().filter(|line| line.starts_with("finding: ")).collect();
    assert_eq!(findings.last(), Some(&NOT_KEPT), "{stdout}");
    assert_close_before_not_kept(&stdout, UNCLOSED, NOT_KEPT);
    assert_eq!(stdout.lines().last(), Some(FAULT), "{stdout}");
    let conn = rusqlite::Connection::open(&f.store).unwrap();
    for table in ["receipts", "invocations"] {
        let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0, "{table}: {stdout}");
    }
}

#[test]
fn stopped_prove_reports_failed_close_before_stop() {
    let f = Fixture::new();
    f.write_test("a", &format!(
        "{}\nimport signal\ndef test_b():\n    assert os.path.exists({:?})\n    open({:?}, 'w').write('started')\n    os.kill(os.getppid(), signal.SIGTERM)\n    time.sleep(600)",
        f.damage("first", None), f.state.path().join("first").to_str().unwrap(), f.state.path().join("stop").to_str().unwrap()
    ));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "1"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(f.state.path().join("first").exists() && f.state.path().join("stop").exists(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    let findings: Vec<_> = stdout.lines().filter(|line| line.starts_with("finding: ")).collect();
    let close = findings.iter().position(|line| *line == UNCLOSED).unwrap_or_else(|| panic!("stdout={stdout}\nstderr={stderr}"));
    let stop = findings.iter().position(|line| line.starts_with("finding: Jin was told to stop; it ended "))
        .unwrap_or_else(|| panic!("stdout={stdout}\nstderr={stderr}"));
    assert!(close < stop, "stdout={stdout}\nstderr={stderr}");
    assert!(findings[stop].ends_with("What finished is not kept."), "stdout={stdout}\nstderr={stderr}");
    let not_kept = findings.iter().position(|line| *line == NOT_KEPT).unwrap_or_else(|| panic!("stdout={stdout}\nstderr={stderr}"));
    assert!(close < not_kept, "stdout={stdout}\nstderr={stderr}");
    assert_eq!(stdout.lines().last(), Some(FAULT), "stdout={stdout}\nstderr={stderr}");
}

#[test]
fn failed_invocation_save_after_results_were_saved_is_not_silent() {
    let f = Fixture::new();
    f.write_test("a", &format!("import sqlite3\ndef test_a():\n    con = sqlite3.connect({:?})\n    con.execute('DROP TABLE invocations')\n    con.commit()\n    con.close()", f.store.to_str().unwrap()));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "1"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.lines().any(|line| line.contains("ran pass") && line.contains("z/test_a.py::test_a")), "{stdout}");
    let not_kept = "finding: store not ready, results not kept: save_invocation: database error: backend error: no such table: invocations";
    let unclosed = "finding: call not closed: store unusable for this call: save_invocation: database error: backend error: no such table: invocations";
    assert_eq!(stdout.lines().filter(|line| line.starts_with("finding: ")).last(), Some(not_kept), "{stdout}");
    assert_close_before_not_kept(&stdout, unclosed, not_kept);
    assert!(stdout.lines().take_while(|line| *line != not_kept).any(|line| {
        line.starts_with("finding: zone:z zut holds; receipt ") && line.ends_with(" written (1 tests).")
    }), "{stdout}");
    assert_eq!(stdout.lines().last(), Some(FAULT), "{stdout}");
    assert!(!stdout.lines().chain(stderr.lines()).any(|line| line.contains("is saved") || line.contains("saves nothing to it")), "stdout={stdout}\nstderr={stderr}");
}

#[test]
fn a_found_failure_takes_precedence_over_a_failed_invocation_save() {
    let f = Fixture::new();
    f.write_test("a", &format!("import sqlite3\ndef test_a():\n    con = sqlite3.connect({:?})\n    con.execute('DROP TABLE invocations')\n    con.commit()\n    con.close()\n    assert False", f.store.to_str().unwrap()));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "1"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.lines().any(|line| line.contains("ran fail") && line.contains("z/test_a.py::test_a")), "{stdout}");
    assert!(stdout.lines().any(|line| line == "finding: store not ready, results not kept: save_invocation: database error: backend error: no such table: invocations"), "{stdout}");
    assert!(stdout.lines().any(|line| line == FAULT), "{stdout}");
    assert!(!stdout.lines().chain(stderr.lines()).any(|line| line.contains("is saved") || line.contains("saves nothing to it")), "stdout={stdout}\nstderr={stderr}");
}

#[test]
fn failed_save_after_bound_says_finished_work_is_not_kept() {
    let f = Fixture::new();
    f.write_test("a", &f.damage("first", Some("slow")));
    f.write_test("b", &format!("import time\ndef test_b():\n    open({:?}, 'w').write('started')\n    time.sleep(120)", f.state.path().join("slow").to_str().unwrap()));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "2", "--within", "20s"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(f.state.path().join("first").exists(), "stdout={stdout}\nstderr={stderr}");
    assert!(f.state.path().join("slow").exists(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(out.status.code(), Some(4), "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.lines().any(|line| {
        line.starts_with("finding: py:z/test_b.py::test_b was stopped at the bound --within gave this invocation after ") && !line.contains("What finished is")
    }), "{stdout}");
    let findings: Vec<_> = stdout.lines().filter(|line| line.starts_with("finding: ")).collect();
    let bound = "finding: the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is not kept.";
    assert_eq!(findings.iter().filter(|line| **line == bound).count(), 1, "{stdout}");
    assert!(findings.iter().position(|line| *line == bound).unwrap() < findings.iter().position(|line| *line == NOT_KEPT).unwrap(), "{stdout}");
    assert_eq!(findings.last(), Some(&NOT_KEPT), "{stdout}");
    assert_close_before_not_kept(&stdout, UNCLOSED, NOT_KEPT);
    assert_eq!(stdout.lines().last(), Some(FAULT), "{stdout}");
    assert!(!stdout.lines().chain(stderr.lines()).any(|line| line.contains("is saved")), "stdout={stdout}\nstderr={stderr}");
}

#[test]
fn good_save_after_bound_says_finished_work_is_saved() {
    let f = Fixture::new();
    f.write_test("a", "def test_a():\n    pass");
    f.write_test("b", &format!("import time\ndef test_b():\n    open({:?}, 'w').write('started')\n    time.sleep(120)", f.state.path().join("slow").to_str().unwrap()));
    f.commit();
    let out = f.prove(&["--full", "--because", "x", "--jobs", "2", "--within", "20s"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(f.state.path().join("slow").exists(), "stdout={stdout}\nstderr={stderr}");
    assert_eq!(out.status.code(), Some(5), "stdout={stdout}\nstderr={stderr}");
    let said: Vec<_> = stdout.lines().chain(stderr.lines()).filter(|line| line.contains("What finished is")).collect();
    assert_eq!(said.len(), 1, "stdout={stdout}\nstderr={stderr}");
    assert_eq!(said[0], "the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is saved. Repeat the same command.", "{stdout}");
    assert_eq!(stdout.lines().last(), Some(said[0]), "{stdout}");
    let id = cjin_repo_git::open_repo(f.repo.path()).unwrap().id.expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(f.state.path(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let observations = db.observations_of(&["py:z/test_a.py::test_a".to_string()]).unwrap();
    assert!(observations.values().flat_map(|records| {
        records.iter().map(|record| match record {
            cjin_store::Recorded::Read(row) => row,
            cjin_store::Recorded::Damaged(_) => panic!("{observations:?}"),
        }).collect::<Vec<_>>()
    }).any(|row| row.outcome == "pass"), "{stdout}");
}
