// codechi:test zit
#![cfg(unix)]

use crate::throwaway_repo;

use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::{Command, Output}};

struct Fixture {
    repo: tempfile::TempDir,
    state: tempfile::TempDir,
    old: PathBuf,
    new: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let repo = throwaway_repo::throwaway_repo(&[
            ("jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nprogram = 'python3'\nroots = ['z']\n[[zone]]\nname = 'z'\npaths = ['z']\n"),
            ("z/__init__.py", ""),
        ]);
        let state = tempfile::tempdir().unwrap();
        fs::create_dir(state.path().join("home")).unwrap();
        fs::create_dir(state.path().join("ting")).unwrap();
        let ting = state.path().join("ccting");
        fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
        fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
        let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
        let old = cjin_store_db::store_path(state.path(), name);
        let new = state.path().join(format!("{name}.2.db"));
        drop(cjin_store_db::open_store(state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap());
        let sql = rusqlite::Connection::open(&old).unwrap();
        sql.execute("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'", []).unwrap();
        sql.execute_batch("DROP TABLE IF EXISTS env_digest_pending;").unwrap();
        drop(sql);
        Self { repo, state, old, new }
    }

    fn run(&self, verb: &str, json: bool) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cjin"));
        cmd.current_dir(self.repo.path()).env_remove("CJIN_CONFIG")
            .env("CJIN_STATE_DIR", self.state.path()).env("HOME", self.state.path().join("home"))
            .env("CCTING_STATE_DIR", self.state.path().join("ting"))
            .env("CJIN_CCTING", self.state.path().join("ccting")).arg(verb);
        if verb != "prune" { cmd.args(["--level", "zut"]); }
        if verb == "prove" { cmd.args(["--base", "main"]); }
        if json { cmd.arg("--json"); }
        cmd.output().unwrap()
    }
}

#[test]
fn opening_old_store_names_it_once() {
    let mut failures = Vec::new();
    for (verb, json, sets_aside) in [
        ("prove", false, true), ("prove", true, true), ("proven", false, false), ("proven", true, false),
        ("prune", false, true), ("prune", true, true),
    ] {
        let case = format!("{verb} {}", if json { "json" } else { "text" });
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let out = f.run(verb, json);
            let stdout = String::from_utf8(out.stdout).unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            if !sets_aside {
                assert!(!stdout.contains("store set aside:") && !stderr.contains("store set aside:"), "{case}: stdout={stdout} stderr={stderr}");
                if json {
                    let document: serde_json::Value = serde_json::from_str(&stdout).unwrap();
                    assert_eq!(document.get("set_aside"), Some(&serde_json::Value::Null), "{case}");
                }
                return;
            }
            let line = format!("store set aside: {} is no longer read; results are kept in {}", f.old.display(), f.new.display());
            assert_eq!(stderr.lines().next(), Some(line.as_str()), "{case}: stdout={stdout} stderr={stderr}");
            if json {
                assert_eq!(stderr.matches("store set aside:").count(), 1, "{case}: {stderr}");
                let document: serde_json::Value = serde_json::from_str(&stdout).unwrap();
                assert_eq!(document["set_aside"], serde_json::json!({"old": f.old.to_str().unwrap(), "new": f.new.to_str().unwrap()}), "{case}");
            } else {
                assert_eq!(stdout.matches("store set aside:").count() + stderr.matches("store set aside:").count(), 1, "{case}: stdout={stdout} stderr={stderr}");
            }
        });
        if let Err(error) = result {
            let detail = error.downcast_ref::<String>().map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("non-string panic");
            failures.push(format!("{case}: {detail}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn read_only_show_reads_the_live_numbered_store_without_the_first_store() {
    use cjin_store::{Observations, SavedRun};

    let f = Fixture::new();
    let id = cjin_repo_git::open_repo(f.repo.path()).unwrap().id.expect("fixture repository has a commit");
    let db = cjin_store_db::open_store(f.state.path(), &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    let result = db.save_run(&SavedRun {
        test: "p:z/test_example.py::test_example", key: "key", rows: &[], duration_ms: Some(1),
        platform: "p", outcome: "skipped", reason: None, output: "", caller: "test", group: None,
    }, &[]).unwrap();
    drop(db);
    fs::remove_file(&f.old).unwrap();
    assert!(f.new.exists());
    let out = Command::new(env!("CARGO_BIN_EXE_cjin"))
        .current_dir(f.repo.path()).env_remove("CJIN_CONFIG")
        .env("CJIN_STATE_DIR", f.state.path()).env("HOME", f.state.path().join("home"))
        .env("CCTING_STATE_DIR", f.state.path().join("ting"))
        .env("CJIN_CCTING", f.state.path().join("ccting"))
        .args(["show", &result]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let words: Vec<_> = stdout.split_whitespace().collect();
    assert_eq!(words.first().copied(), Some(result.as_str()));
    assert_eq!(words.get(3).copied(), Some("skip"));
    assert_eq!(words.get(5).copied(), Some("p:z/test_example.py::test_example:"));
}

#[test]
fn later_open_does_not_name_the_store() {
    let f = Fixture::new();
    let first = f.run("prune", true);
    let first_stderr = String::from_utf8(first.stderr).unwrap();
    let line = format!("store set aside: {} is no longer read; results are kept in {}", f.old.display(), f.new.display());
    assert_eq!(first_stderr.lines().next(), Some(line.as_str()), "first prune: {first_stderr}");
    let first_document: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(first_document["set_aside"], serde_json::json!({"old": f.old.to_str().unwrap(), "new": f.new.to_str().unwrap()}));
    let out = f.run("prune", true);
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!stdout.contains("store set aside:") && !stderr.contains("store set aside:"), "stdout={stdout} stderr={stderr}");
    let document: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(document.get("set_aside"), Some(&serde_json::Value::Null));
}
