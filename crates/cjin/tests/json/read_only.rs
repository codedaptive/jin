// codechi:test rit
use super::Fixture;
use std::fs;
use std::process::Command;

fn fake_ting(fixture: &Fixture) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let program = fixture.0.join("ccting");
    fs::write(&program, r#"#!/bin/sh
case "$1" in
  --version) echo "1.0.1 (fixture)" ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  status) echo '{"initialized":true,"version":"1.0.1","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}' ;;
  *) exit 2 ;;
esac
"#).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    program
}

#[cfg(unix)]
#[test]
fn plan_and_proven_create_no_state_and_full_takes_a_zone() {
    let fixture = Fixture::new();
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["init", "-q", "-b", "main"]).status().unwrap().success());
    fs::create_dir_all(repo.path().join("crates/cjin-store/src")).unwrap();
    fs::write(repo.path().join("jin.toml"), "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']\n").unwrap();
    fs::write(repo.path().join("crates/cjin-store/src/lib.rs"), "pub fn store() {}\n").unwrap();
    assert!(Command::new("git").current_dir(repo.path())
        .args(["add", "jin.toml", "crates/cjin-store/src/lib.rs"]).status().unwrap().success());
    assert!(Command::new("git").current_dir(repo.path())
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "initial"])
        .status().unwrap().success());
    let ting = fake_ting(&fixture);
    let state = fixture.0.join("state");
    let run = |args: &[&str]| {
        let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .env("CJIN_STATE_DIR", &state).env("CJIN_CCTING", &ting).args(args).arg("--json").output().unwrap();
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
        (out.status.code(), value)
    };
    let (code, plan) = run(&["prove", "--level", "zut", "--plan", "--include-ignored", "--full", "--because", "one zone", "--zone", "store"]);
    assert_eq!(code, Some(0), "{plan}");
    assert!(plan.to_string().contains("every test (full run: one zone)"), "{plan}");
    let (code, proven) = run(&["proven", "--level", "zut", "--zone", "store"]);
    assert_eq!(code, Some(1), "{proven}");
    assert!(!state.exists(), "a read-only verb created {}", state.display());
}
