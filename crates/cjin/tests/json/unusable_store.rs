// codechi:test rit
#![cfg(unix)]
use super::{throwaway_repo, Fixture};
use std::{fs, os::unix::fs::PermissionsExt};

const ZONELESS: &str = "levels=['zut','zit','rit']";
const STORE_ZONE: &str = "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']";

macro_rules! unusable_store_cases {
    ($( $name:ident: ($args:expr, $exit:expr, $config:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let fixture = Fixture::new();
                let repo_dir = throwaway_repo(&[
                    ("jin.toml", $config),
                    ("crates/cjin-store/src/lib.rs", "pub fn store() {}\n"),
                    ("crates/cjin/Cargo.toml", "[package]\nname = 'fixture'\nversion = '0.1.0'\n"),
                ]);
                let repo = cjin_repo_git::open_repo(repo_dir.path()).unwrap();
                let path = cjin_store_db::store_path(&fixture.0, &repo.id);
                drop(cjin_store_db::open_store(&fixture.0, &repo.id, ccsrv_db::OpenMode::Write).unwrap());
                {
                    let conn = rusqlite::Connection::open(&path).unwrap();
                    assert_eq!(conn.execute(
                        "UPDATE _storagekit_migrations SET version = version + 1 WHERE kit_id = 'ccjin'",
                        [],
                    ).unwrap(), 1);
                }
                let before = fs::read(&path).unwrap();
                let ting = fixture.0.join("ccting");
                fs::write(&ting, r#"#!/bin/sh
case "$1" in
  --version) echo "1.0.1 (fixture)" ;;
  tests) echo '{"tests":[]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":[],"testLevels":{},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"#).unwrap();
                fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
                let out = fixture.command().current_dir(repo_dir.path()).env("CJIN_CONFIG", repo_dir.path().join("jin.toml"))
                    .env("CJIN_CCTING", &ting).env("CCTING_STATE_DIR", fixture.0.join("ting")).args($args).output().unwrap();
                let stderr = String::from_utf8_lossy(&out.stderr);
                assert_eq!(out.status.code(), Some($exit), "{out:?}");
                let diagnostics: Vec<_> = stderr.lines().filter(|line| line.contains(&*path.to_string_lossy())).collect();
                assert_eq!(diagnostics.len(), 1, "{stderr}");
                assert!(diagnostics[0].contains("newer"), "{stderr}");
                assert_eq!(fs::read(&path).unwrap(), before);
            }
        )+
    };
}

#[cfg(unix)]
unusable_store_cases! {
    show: (["show"].as_slice(), 0, ZONELESS),
    tests_for: (["tests-for", "crates/cjin/Cargo.toml"].as_slice(), 0, ZONELESS),
    proven: (["proven", "--level", "zut"].as_slice(), 1, ZONELESS),
    prove_plan: (["prove", "--level", "zut", "--plan", "--full", "--because", "x", "--zone", "store"].as_slice(), 0, STORE_ZONE),
    forget: (["forget", "p:missing", "--because", "x"].as_slice(), 0, ZONELESS),
}
