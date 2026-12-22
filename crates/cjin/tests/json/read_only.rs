// codechi:test rit
#![cfg(unix)]
use super::{throwaway_repo, Fixture};
use std::fs;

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

#[test]
fn plan_and_proven_create_no_state_and_full_takes_a_zone() {
    let fixture = Fixture::new();
    let repo = throwaway_repo(&[
        ("jin.toml", "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']\n"),
        ("crates/cjin-store/src/lib.rs", "pub fn store() {}\n"),
    ]);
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

#[test]
fn plan_and_proven_leave_an_existing_store_unchanged() {
    use std::{collections::BTreeMap, path::{Path, PathBuf}};

    fn files(root: &Path, dir: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                files(root, &path, found);
            } else {
                found.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap());
            }
        }
    }

    fn store_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        files(root, root, &mut found);
        let idle = |wal: PathBuf| found.get(&wal).is_none_or(Vec::is_empty);
        let working: Vec<PathBuf> = found.keys().filter(|path| {
            let name = path.to_string_lossy();
            match (name.strip_suffix("-wal"), name.strip_suffix("-shm")) {
                (Some(_), _) => found[*path].is_empty(),
                (_, Some(db)) => idle(PathBuf::from(format!("{db}-wal"))),
                _ => false,
            }
        }).cloned().collect();
        for path in working {
            found.remove(&path);
        }
        found
    }

    let fixture = Fixture::new();
    let repo = throwaway_repo(&[
        ("jin.toml", "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']\n"),
        ("crates/cjin-store/src/lib.rs", "pub fn store() {}\n"),
    ]);
    let ting = fake_ting(&fixture);
    let state = fixture.0.join("state");
    let run = |args: &[&str]| {
        let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .env("CJIN_STATE_DIR", &state).env("CJIN_CCTING", &ting).args(args).arg("--json").output().unwrap();
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
        (out.status.code(), value)
    };
    let (code, result) = run(&["prove", "--level", "zut", "--zone", "store"]);
    assert_eq!(code, Some(0), "{result}");
    let before = store_files(&state);
    assert!(!before.is_empty(), "write-mode prove did not create a store");
    for (args, exits) in [
        (&["prove", "--level", "zut", "--plan", "--zone", "store"][..], &[0][..]),
        (&["proven", "--level", "zut", "--zone", "store"][..], &[0, 1][..]),
    ] {
        let (code, result) = run(args);
        assert!(code.is_some_and(|code| exits.contains(&code)), "{args:?}: {result}");
        assert_eq!(before, store_files(&state), "{args:?} changed the state folder");
    }
}
