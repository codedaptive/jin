// codechi:test rit
//! Rulings 37 and 38 through the command: `--full --zone` is taken, and `prove --plan` and `proven` create nothing.
use super::Fixture;
use std::fs;

/// A stand-in for ccting: version 1.0.1, no test files, and a reach with no test.
fn fake_ting(fixture: &Fixture) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let program = fixture.0.join("ccting");
    fs::write(&program, r#"#!/bin/sh
case "$1" in
  --version) echo "1.0.1 (fixture)" ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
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
    fixture.config("levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']");
    let ting = fake_ting(&fixture);
    let state = fixture.0.join("state");
    let run = |args: &[&str]| {
        let out = fixture.command().env("CJIN_STATE_DIR", &state).env("CJIN_CCTING", &ting).args(args).arg("--json").output().unwrap();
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
