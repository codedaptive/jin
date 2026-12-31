// codechi:test rit
#![cfg(unix)]
use super::{throwaway_repo, Fixture};
use std::{fs, os::unix::fs::PermissionsExt};

const ZONELESS: &str = "levels=['zut','zit','rit']";
const STORE_ZONE: &str = "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']";

macro_rules! unusable_store_cases {
    ($( $name:ident: ($args:expr, $config:expr) ),+ $(,)?) => {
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
                let path = cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(repo.id.as_deref().expect("fixture repository has a commit"), cfg!(windows)));
                drop(cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(repo.id.as_deref().expect("fixture repository has a commit"), cfg!(windows)), repo.id.as_deref().expect("fixture repository has a commit"), ccsrv_db::OpenMode::Write).unwrap());
                let conn = rusqlite::Connection::open(&path).unwrap();
                let version: i64 = conn.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id = 'ccjin'", [], |row| row.get(0)).unwrap();
                assert_eq!(conn.execute(
                    "UPDATE _storagekit_migrations SET version = version + 1 WHERE kit_id = 'ccjin'",
                    [],
                ).unwrap(), 1);
                drop(conn);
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
                assert_eq!(out.status.code(), Some(4), "{out:?}");
                let diagnostics: Vec<_> = stderr.lines().filter(|line| line.contains(&*path.to_string_lossy())).collect();
                assert_eq!(diagnostics.len(), 1, "{stderr}");
                let expected = format!("store not ready, nothing run: the database {} has schema {}, newer than this program's {version}; install the newer program", path.display(), version + 1);
                assert_eq!(diagnostics[0], expected, "{stderr}");
                assert_eq!(stderr.lines().last(), Some("cjin: tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{stderr}");
                assert_eq!(fs::read(&path).unwrap(), before);
            }
        )+
    };
}

unusable_store_cases! {
    show: (["show"].as_slice(), ZONELESS),
    tests_for: (["tests-for", "crates/cjin/Cargo.toml"].as_slice(), ZONELESS),
    proven: (["proven", "--level", "zut"].as_slice(), ZONELESS),
    prove_plan: (["prove", "--level", "zut", "--plan", "--full", "--because", "x", "--zone", "store"].as_slice(), STORE_ZONE),
    forget: (["forget", "p:missing", "--because", "x"].as_slice(), ZONELESS),
}
