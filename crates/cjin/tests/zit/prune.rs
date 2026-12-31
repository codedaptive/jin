// codechi:test zit

use crate::scratch_ting;
use crate::cjin_under_test;
use crate::throwaway_repo;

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
        let ting = scratch_ting::ScratchTing::stand_in();
        let repo = throwaway_repo::throwaway_repo(&[("jin.toml", "levels=['zut','zit','rit']\n")]);
        let state = tempfile::tempdir().unwrap();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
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
            test: "p:test", key: &format!("k{i}"), rows: &[], duration_ms: Some(1),
            platform: "p", outcome: "pass", reason: None, output: &output, caller: "test", group: None,
        }, &[]).unwrap();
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

#[cfg(unix)]
#[test]
fn prune_reports_open_rewrite_when_live_set_is_unavailable() {
    let original_path = std::env::var_os("PATH").unwrap();
    let git = std::env::split_paths(&original_path).map(|dir| dir.join("git"))
        .find(|path| path.is_file()).unwrap().canonicalize().unwrap();
    for json in [false, true] {
        let fixture = PruneFixture::new();
        let name = cjin_store_db::repo_folder_name(&fixture.id, cfg!(windows));
        drop(cjin_store_db::open_store(fixture.state.path(), name, &fixture.id, ccsrv_db::OpenMode::Write).unwrap());
        let path = cjin_store_db::store_path(fixture.state.path(), name);
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch("INSERT INTO env_digest_pending (slot) VALUES (0);
            INSERT INTO receipt_caller_env (receipt, name, value)
            VALUES ('prune-receipt', 'PRUNE_NOTICE_UNIQUE', 'prune-raw-secret');").unwrap();
        drop(db);
        let bin = tempfile::tempdir().unwrap();
        scratch_ting::write_program(&bin.path().join("git"),
            "#!/bin/sh\nif [ \"$3\" = worktree ] && [ \"$4\" = list ]; then exit 1; fi\nexec \"$PRUNE_REAL_GIT\" \"$@\"\n", "");
        let path_env = std::env::join_paths(std::iter::once(bin.path().to_path_buf())
            .chain(std::env::split_paths(&original_path))).unwrap();
        let out = fixture.command().env("PATH", path_env).env("PRUNE_REAL_GIT", &git)
            .args(json.then_some("--json")).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "json={json}");
        let stdout = String::from_utf8(out.stdout).unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(!stdout.contains("prune-raw-secret") && !stderr.contains("prune-raw-secret"));
        let db = rusqlite::Connection::open(&path).unwrap();
        let value: String = db.query_row(
            "SELECT value FROM receipt_caller_env WHERE name = 'PRUNE_NOTICE_UNIQUE'", [], |row| row.get(0),
        ).unwrap();
        assert!(value != "prune-raw-secret" && !value.is_empty());
        assert!(!stdout.contains(&value) && !stderr.contains(&value));
        if json {
            let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(report["fault"]["reason"], "store-not-ready");
            assert!(report["refusal"].as_str().unwrap().contains("git did not name the live folders and branches"));
            let findings = report["findings"].as_array().unwrap();
            assert_eq!(findings.iter().filter(|line| line.as_str().is_some_and(|line| {
                line.contains("PRUNE_NOTICE_UNIQUE") && line.contains("replaced by its digest")
            })).count(), 1, "json={json}");
        } else {
            assert!(stderr.contains("git did not name the live folders and branches"));
            assert_eq!(stderr.lines().filter(|line| line.starts_with("finding: ")
                && line.contains("PRUNE_NOTICE_UNIQUE") && line.contains("replaced by its digest")).count(), 1, "json={json}");
        }
    }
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
