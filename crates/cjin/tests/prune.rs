// codechi:test zit

#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;

use cjin_store::{Observations, SavedRun};
use std::path::Path;

struct PruneFixture {
    ting: scratch_ting::ScratchTing,
    repo: tempfile::TempDir,
    state: tempfile::TempDir,
    id: String,
}

impl PruneFixture {
    fn new() -> Self {
        let ting = scratch_ting::ScratchTing::new();
        ting.write_wrapper("#!/bin/sh\nexit 2\n", "@echo off\r\nexit /b 2\r\n");
        let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
        let state = tempfile::tempdir().unwrap();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
        Self { ting, repo, state, id }
    }

    fn command(&self) -> std::process::Command {
        let mut command = cjin_under_test::cjin_under_test(&self.ting.cjin());
        command.current_dir(self.repo.path()).env("CJIN_CONFIG", self.repo.path().join("jin.toml"))
            .env("CJIN_STATE_DIR", self.state.path()).arg("prune");
        command
    }
}

fn seed(state: &Path, id: &str) {
    let db = cjin_store_db::open_store(state, cjin_store_db::repo_folder_name(id, cfg!(windows)), id, ccsrv_db::OpenMode::Write).unwrap();
    let output = "x".repeat(200_000);
    for i in 1..=7 {
        db.save_run(&SavedRun {
            test: "p:test", key: &format!("k{i}"), rows: &[], duration_ms: 1,
            platform: "p", outcome: "pass", reason: None, output: &output, caller: "test", group: None,
        }).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn prune(json: bool, prepare: impl FnOnce(&Path, &str)) -> (tempfile::TempDir, std::process::Output) {
    let fixture = PruneFixture::new();
    prepare(fixture.state.path(), &fixture.id);
    let out = fixture.command().args(json.then_some("--json")).output().unwrap();
    (fixture.state, out)
}

#[test]
fn prune_counts_removed_results_and_shrinks_the_store() {
    for json in [true, false] {
        let (_, out) = prune(json, seed);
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
fn concurrent_prunes_preserve_the_store() {
    let fixture = PruneFixture::new();
    seed(fixture.state.path(), &fixture.id);
    let spawn = || fixture.command().stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped()).spawn().unwrap();
    let first = spawn();
    let second = spawn();
    let mut removed = 0;
    let mut successes = 0;
    for out in [first.wait_with_output().unwrap(), second.wait_with_output().unwrap()] {
        match out.status.code() {
            Some(0) => {
                successes += 1;
                let stdout = String::from_utf8(out.stdout).unwrap();
                let first = stdout.lines().next().unwrap();
                let count = first.strip_prefix("prune removed ").unwrap().split_once(" results, ").unwrap().0;
                removed += count.parse::<usize>().unwrap();
            }
            Some(4) => {
                let stderr = String::from_utf8(out.stderr).unwrap();
                let last = stderr.lines().last().unwrap();
                assert!(last.starts_with("cjin: tool fault: store-not-ready;") && stderr.contains("a prune is running"), "{stderr}");
            }
            _ => panic!("unexpected prune result: {out:?}"),
        }
    }
    assert!(successes > 0);
    assert_eq!(removed, 5);
    let db = cjin_store_db::open_store(fixture.state.path(), cjin_store_db::repo_folder_name(&fixture.id, cfg!(windows)), &fixture.id, ccsrv_db::OpenMode::ReadOnly).unwrap();
    let observations = db.observations_of(&["p:test".into()]).unwrap();
    assert_eq!(observations.values().flatten().map(|record| match record {
        cjin_store::Recorded::Read(_) => 1,
        cjin_store::Recorded::Damaged(_) => panic!("{observations:?}"),
    }).sum::<usize>(), 2);
}

#[test]
fn prune_on_a_store_it_cannot_open_is_store_not_ready() {
    let bytes = b"not a database";
    let mut path = std::path::PathBuf::new();
    let (_state, out) = prune(false, |state, id| {
        path = cjin_store_db::store_path(state, cjin_store_db::repo_folder_name(id, cfg!(windows)));
        std::fs::write(&path, bytes).unwrap();
    });
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.lines().last().unwrap().starts_with("cjin: tool fault: store-not-ready;"), "{stderr}");
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
