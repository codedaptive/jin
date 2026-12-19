// codechi:test rit
#![cfg(unix)]

use super::Fixture;
use cjin_store::History;
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

fn call_state(state: &Path, repo: &Path) -> Result<(usize, i64), String> {
    let db = cjin_store_db::open_store(
        state, &cjin_repo_git::open_repo(repo)?.id, ccsrv_db::OpenMode::Write,
    )?;
    let unclosed = db.unclosed_calls()?.len();
    let probe = db.start_call(1, 1)?;
    db.close_call(probe, None)?;
    Ok((unclosed, probe))
}

#[test]
fn only_non_plan_prove_starts_and_closes_one_call() {
    let rows: [(&[&str], i64); 3] = [
        (&["prove", "--level", "zut"], 2),
        (&["prove", "--level", "zut", "--plan"], 1),
        (&["proven", "--level", "zut"], 1),
    ];
    let mut failures = Vec::new();
    for (i, (args, expected)) in rows.into_iter().enumerate() {
        let fixture = Fixture::new();
        fixture.config("levels=['zut']");
        let repo = tempfile::tempdir().unwrap();
        assert!(Command::new("git").current_dir(repo.path())
            .args(["init", "-q", "-b", "main"]).status().unwrap().success());
        assert!(Command::new("git").current_dir(repo.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm"])
            .arg(format!("row {i}")).status().unwrap().success());
        let ting = fixture.0.join("ccting");
        fs::write(&ting, "#!/bin/sh\n[ \"$1\" = --version ] || exit 2\necho '1.0.1 (fixture)'\n").unwrap();
        fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
        let output = fixture.command().current_dir(repo.path()).env("CJIN_CCTING", ting)
            .args(args).output().unwrap();
        let actual = call_state(&fixture.0, repo.path());
        if actual != Ok((0, expected)) {
            failures.push(format!(
                "{args:?}: expected (unclosed, probe) = (0, {expected}), got {actual:?}; {output:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
