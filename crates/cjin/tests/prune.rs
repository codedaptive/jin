// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;

use ccsrv_db::OpenMode;
use cjin_store::{Observations, SavedRun};
use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use std::{fs, process::Command};

fn repository() -> tempfile::TempDir {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("jin.toml"), "levels=['zut','zit','rit']\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "jin.toml"],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"],
    ] {
        assert!(Command::new("git").current_dir(repo.path()).args(args).status().unwrap().success());
    }
    repo
}

#[test]
fn prune_counts_removed_runs_and_shrinks_the_store() {
    let output = "x".repeat(200_000);
    for json in [true, false] {
        let repo = repository();
        let ting = ScratchTing::new();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
        let db = cjin_store_db::open_store(&ting.jin_state(), &id, OpenMode::Write).unwrap();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6", "k7"] {
            db.save_run(&SavedRun {
                test: "a", key, rows: &[], duration_ms: 42, platform: "p", outcome: "pass",
                output: &output, caller: "test", group: None,
            }).unwrap();
        }
        drop(db);
        let mut command = cjin_under_test(&ting.cjin());
        command.current_dir(repo.path()).env("CCTING_STATE_DIR", ting.ting_state()).arg("prune");
        if json { command.arg("--json"); }
        let out = command.output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        if json {
            let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(report["pruned"], true);
            assert_eq!(report["results"], 2);
            assert_eq!(report["outputs"], 2);
            assert_eq!(report["receipts"], 0);
            assert!(report["bytes_after"].as_u64().unwrap() < report["bytes_before"].as_u64().unwrap(), "{report}");
        } else {
            assert!(out.stdout.starts_with(b"prune removed 2 results"), "{out:?}");
        }
    }
}

#[test]
fn prune_reports_an_unopenable_store_as_a_tool_fault() {
    let repo = repository();
    let ting = ScratchTing::new();
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
    let path = cjin_store_db::store_path(&ting.jin_state(), &id);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"not a database").unwrap();
    let out = cjin_under_test(&ting.cjin()).current_dir(repo.path())
        .env("CCTING_STATE_DIR", ting.ting_state()).arg("prune").output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.trim_end().lines().next_back().unwrap().starts_with("tool fault: store-unusable;"), "{stderr}");
}
