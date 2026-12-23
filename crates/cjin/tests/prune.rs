// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

use cjin_store::{Observations, SavedRun};
use std::path::Path;

fn prune(json: bool, prepare: impl FnOnce(&Path, &str)) -> (tempfile::TempDir, std::process::Output) {
    let ting = scratch_ting::ScratchTing::new();
    std::fs::write(ting.wrapper(), "#!/bin/sh\nexit 2\n").unwrap();
    let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
    let state = tempfile::tempdir().unwrap();
    prepare(state.path(), &cjin_repo_git::open_repo(repo.path()).unwrap().id);
    let out = cjin_under_test::cjin_under_test(&ting.cjin())
        .current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .env("CJIN_STATE_DIR", state.path()).arg("prune").args(json.then_some("--json"))
        .output().unwrap();
    (state, out)
}

#[test]
fn prune_counts_removed_results_and_shrinks_the_store() {
    for json in [true, false] {
        let (_, out) = prune(json, |state, id| {
            let db = cjin_store_db::open_store(state, id, ccsrv_db::OpenMode::Write).unwrap();
            let output = "x".repeat(200_000);
            for i in 1..=7 {
                db.save_run(&SavedRun {
                    test: "p:test", key: &format!("k{i}"), rows: &[], duration_ms: 1,
                    platform: "p", outcome: "pass", output: &output, caller: "test", group: None,
                }).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        });
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        if json {
            let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(report["results"], 5);
            assert_eq!(report["receipts"], 0);
            assert_eq!(report["outputs"], 6, "{report}");
            assert!(report["bytes_after"].as_u64().unwrap() < report["bytes_before"].as_u64().unwrap(), "{report}");
        } else {
            assert!(out.stdout.starts_with(b"prune removed 5 results, 0 receipts and 6 outputs.\n"), "{out:?}");
        }
    }
}

#[test]
fn prune_on_a_store_it_cannot_open_is_store_not_ready() {
    let bytes = b"not a database";
    let mut path = std::path::PathBuf::new();
    let (_state, out) = prune(false, |state, id| {
        path = cjin_store_db::store_path(state, id);
        std::fs::write(&path, bytes).unwrap();
    });
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.lines().last().unwrap().starts_with("tool fault: store-not-ready;"), "{stderr}");
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
