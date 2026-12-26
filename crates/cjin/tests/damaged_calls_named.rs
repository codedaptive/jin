// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

use cjin_store::{CallKind, CallStart, History, Observations, SavedRun};
use std::process::Output;

const CALL: &str = "a call record Jin cannot read (its folder cannot be read); it holds nothing";
const HOLD: &str = "a hold Jin cannot read (its time cannot be read); it holds nothing";
const TEST: &str = "py:z/test_pass.py::test_pass";

struct Fixture {
    repo: tempfile::TempDir,
    state: tempfile::TempDir,
    ting: scratch_ting::ScratchTing,
    id: String,
}

impl Fixture {
    fn new() -> Self {
        let repo = throwaway_repo::throwaway_repo(&[
            ("jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['z']\n[[zone]]\nname = 'z'\npaths = ['z']\n"),
            (".gitignore", ".ccting/\n__pycache__/\n.pytest_cache/\n"),
            ("z/__init__.py", ""),
            ("z/test_pass.py", "# codechi:test zut\ndef test_pass():\n    assert True\n"),
        ]);
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
        let state = tempfile::tempdir().unwrap();
        let ting = scratch_ting::ScratchTing::new();
        ting.write_wrapper(r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.1.4","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##, "");
        let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
        let db = cjin_store_db::open_store(state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap();
        db.save_run(&SavedRun {
            test: "p:error", key: "error", rows: &[], duration_ms: 1, platform: "p",
            outcome: "error", reason: None, output: "failed", caller: "test", group: None,
        }).unwrap();
        db.start_call(&CallStart {
            pid: u32::MAX, started_ms: 1, folder: repo.path().join("other"),
            commit: None, kind: CallKind::Prove,
        }).unwrap();
        db.save_run(&SavedRun {
            test: "p:held", key: "held", rows: &[], duration_ms: 1, platform: "p",
            outcome: "pass", reason: None, output: "", caller: "test", group: None,
        }).unwrap();
        drop(db);
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(state.path(), name)).unwrap();
        let call: i64 = sql.query_row("SELECT id FROM calls", [], |row| row.get(0)).unwrap();
        assert_eq!(sql.execute("UPDATE calls SET folder=X'ff' WHERE id=?1", [call]).unwrap(), 1);
        assert_eq!(sql.execute(
            "UPDATE holds SET id=X'ff' WHERE holder='call' AND name=?1 AND what='written'",
            [call.to_string()],
        ).unwrap(), 1);
        drop(sql);
        Self { repo, state, ting, id }
    }

    fn run(&self, args: &[&str]) -> Output {
        cjin_under_test::cjin_under_test(&self.ting.cjin())
            .current_dir(self.repo.path())
            .env("CJIN_CONFIG", self.repo.path().join("jin.toml"))
            .env("CJIN_STATE_DIR", self.state.path())
            .env("CCTING_STATE_DIR", self.state.path().join("ting"))
            .args(args).output().unwrap()
    }
}

fn findings(out: &Output, json: bool) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    if json {
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let findings = report["findings"].as_array().unwrap();
        for expected in [CALL, HOLD] {
            assert_eq!(findings.iter().filter(|line| line.as_str() == Some(expected)).count(), 1, "{report}");
        }
    } else {
        let text = String::from_utf8_lossy(&out.stdout);
        for expected in [CALL, HOLD] {
            let line = format!("finding: {expected}");
            assert_eq!(text.lines().filter(|actual| *actual == line).count(), 1, "{text}");
        }
    }
}

fn prove(json: bool) {
    let fixture = Fixture::new();
    let mut args = vec!["prove", "--level", "zut", "--full", "--because", "test findings"];
    args.extend(json.then_some("--json"));
    let out = fixture.run(&args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let db = cjin_store_db::open_store(fixture.state.path(), cjin_store_db::repo_folder_name(&fixture.id, cfg!(windows)), &fixture.id, ccsrv_db::OpenMode::ReadOnly).unwrap();
    assert!(!db.observations_of(&[TEST.into()]).unwrap().is_empty(), "{out:?}");
    findings(&out, json);
}

fn prune(json: bool) {
    let fixture = Fixture::new();
    let mut args = vec!["prune"];
    args.extend(json.then_some("--json"));
    findings(&fixture.run(&args), json);
}

macro_rules! rows {
    ($($name:ident: $verb:ident($json:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() { $verb($json); }
    )+};
}

rows! {
    prove_text: prove(false),
    prove_json: prove(true),
    prune_text: prune(false),
    prune_json: prune(true),
}

#[test]
fn prune_names_two_alike_call_records_each() {
    for json in [false, true] {
        let fixture = Fixture::new();
        let name = cjin_store_db::repo_folder_name(&fixture.id, cfg!(windows));
        let db = cjin_store_db::open_store(fixture.state.path(), name, &fixture.id, ccsrv_db::OpenMode::Write).unwrap();
        db.start_call(&CallStart {
            pid: u32::MAX - 1, started_ms: 2, folder: fixture.repo.path().join("third"),
            commit: None, kind: CallKind::Prove,
        }).unwrap();
        db.save_run(&SavedRun {
            test: "p:third", key: "third", rows: &[], duration_ms: 1, platform: "p",
            outcome: "pass", reason: None, output: "", caller: "test", group: None,
        }).unwrap();
        drop(db);
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(fixture.state.path(), name)).unwrap();
        assert_eq!(sql.execute("UPDATE calls SET folder=X'ff' WHERE pid=?1", [i64::from(u32::MAX - 1)]).unwrap(), 1);
        drop(sql);
        let mut args = vec!["prune"];
        args.extend(json.then_some("--json"));
        let out = fixture.run(&args);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let named = if json {
            let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            report["findings"].as_array().unwrap().iter().filter(|line| line.as_str() == Some(CALL)).count()
        } else {
            let line = format!("finding: {CALL}");
            String::from_utf8_lossy(&out.stdout).lines().filter(|actual| *actual == line).count()
        };
        assert_eq!(named, 2, "{out:?}");
    }
}

#[test]
fn forget_text() {
    let fixture = Fixture::new();
    let out = fixture.run(&["forget", "p:error", "--because", "flaky machine"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of p:error."), "{out:?}");
    findings(&out, false);
}
