// codechi:test zit

use crate::scratch_ting;

use ccsrv_db::OpenMode;
use cjin_store::{Observations, SavedRun};
use crate::scratch_ting::ScratchTing;
use std::{fs, process::Command, time::Duration};

#[test]
fn a_saving_prove_keeps_only_the_two_newest_codes() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let state = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
    let ting = ScratchTing::stand_in();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("jin.toml"), "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['z']\n[[zone]]\nname = 'z'\npaths = ['z']\n").unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n.pytest_cache/\n").unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    fs::write(top.join("z/test_pass.py"), "# codechi:test zut\ndef test_pass():\n    assert True\n").unwrap();
    let fake = scratch_ting::write_program(&ting.wrapper().with_file_name("ccting-fake"), r#"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.1.4","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"#, concat!(
        "@echo off\r\n",
        r#"if "%~1"=="--version" goto version"#, "\r\n",
        r#"if "%~1"=="status" goto status"#, "\r\n",
        r#"if "%~1"=="tests" goto tests"#, "\r\n",
        r#"if "%~1"=="affected" goto affected"#, "\r\n",
        "exit /b 2\r\n",
        ":version\r\necho 1.0.1 (fixture)\r\nexit /b 0\r\n",
        ":status\r\n",
        r#"set "top=%~3""#, "\r\n",
        r#"echo {"initialized":true,"projectPath":"%top:\=\\%","version":"1.1.4","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "\r\n",
        "exit /b 0\r\n",
        ":tests\r\n",
        r#"echo {"tests":[]}"#, "\r\n",
        "exit /b 0\r\n",
        ":affected\r\nmore >nul\r\n",
        r#"echo {"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}"#, "\r\n",
        "exit /b 0\r\n",
    ));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "code"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let test = "py:z/test_pass.py::test_pass";
    let repo = cjin_repo_git::open_repo(top).unwrap();
    let name = cjin_store_db::repo_folder_name(repo.id.as_deref().expect("fixture repository has a commit"), cfg!(windows));
    let store = cjin_store_db::open_store(state.path(), name, repo.id.as_deref().expect("fixture repository has a commit"), OpenMode::Write).unwrap();
    let mut ids = Vec::new();
    for key in ["k1", "k2", "k3"] {
        let rows = [cjin_rows::Row::new(cjin_rows::WT, "z/test_pass.py", key)];
        ids.push(store.save_run(&SavedRun {
            test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "pass", reason: None, output: "", caller: "test", group: None,
        }).unwrap());
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(store);

    let prove = |args: &[&str]| ting.cjin().current_dir(top).env("CJIN_CCTING", &fake).env("CJIN_STATE_DIR", state.path())
        .env("CCTING_STATE_DIR", state.path().join("ting")).env("CCTING_DAEMON_RETRY_MS", "0")
        .args(["prove", "--level", "zut"]).args(args).arg("--json").output().unwrap();
    let plan = prove(&["--plan"]);
    assert_eq!(plan.status.code(), Some(0), "{plan:?}");
    let store = cjin_store_db::open_store(state.path(), name, repo.id.as_deref().expect("fixture repository has a commit"), OpenMode::ReadOnly).unwrap();
    for (key, id) in ["k1", "k2", "k3"].iter().zip(&ids) {
        assert!(store.observation_of(id).unwrap().is_some(), "plan pruned {key}");
    }
    drop(store);

    let out = prove(&["--full", "--because", "test pruning"]);
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!((out.status.code(), report["ran"].as_i64()), (Some(0), Some(1)), "{report}\nstderr: {}", String::from_utf8_lossy(&out.stderr));

    let store = cjin_store_db::open_store(state.path(), name, repo.id.as_deref().expect("fixture repository has a commit"), OpenMode::Write).unwrap();
    let observations = store.observations_of(&[test.to_string()]).unwrap();
    let fresh: Vec<_> = observations.values().flatten().map(|record| match record {
        cjin_store::Recorded::Read(row) => row,
        cjin_store::Recorded::Damaged(_) => panic!("{observations:?}"),
    }).filter(|o| !ids.contains(&o.id)).collect();
    assert_eq!(fresh.len(), 1, "{observations:?}");
    ids.push(fresh[0].id.clone());
    for (id, (key, kept)) in ids.iter().zip([("k1", false), ("k2", false), ("k3", true), ("fresh", true)]) {
        assert_eq!(store.observation_of(id).unwrap().is_some(), kept, "{key}");
    }
}
