// codechi:test rit
#![cfg(unix)]
use super::Fixture;
use std::{fs, os::unix::fs::PermissionsExt};

const ZONELESS: &str = "levels=['zut','zit','rit']";
const STORE_ZONE: &str = "levels=['zut']\n[[zone]]\nname='store'\npaths=['crates/cjin-store']";

macro_rules! unusable_store_cases {
    ($( $name:ident: ($args:expr, $exit:expr, $config:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let fixture = Fixture::new();
                fixture.config($config);
                let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
                let path = cjin_store_db::store_path(&fixture.0, &repo.id);
                drop(fixture.store());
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
                let out = fixture.command().env("CJIN_CCTING", &ting).env("CCTING_STATE_DIR", fixture.0.join("ting")).args($args).output().unwrap();
                let stderr = String::from_utf8_lossy(&out.stderr);
                assert_eq!(out.status.code(), Some($exit), "{out:?}");
                let diagnostics: Vec<_> = stderr.lines().filter(|line| line.contains(&*path.to_string_lossy())).collect();
                assert_eq!(diagnostics.len(), 1, "{stderr}");
                assert!(diagnostics[0].contains("newer"), "{stderr}");
                if stringify!($name) == "tests_for" {
                    assert!(out.stdout.is_empty(), "{out:?}");
                    assert_eq!(stderr.lines().filter(|line| *line == "1 file left out because Jin could not use its store; the same command checks it again").count(), 1, "{stderr}");
                }
                if stringify!($name) == "tests_for_json" {
                    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
                    assert_eq!(value["tests"], serde_json::json!([]));
                    assert_eq!(value["not_known"], serde_json::json!([{"path":"crates/cjin/Cargo.toml","reason":"store-unusable"}]));
                }
                assert_eq!(fs::read(&path).unwrap(), before);
            }
        )+
    };
}

#[cfg(unix)]
unusable_store_cases! {
    show: (["show"].as_slice(), 0, ZONELESS),
    tests_for: (["tests-for", "crates/cjin/Cargo.toml"].as_slice(), 0, ZONELESS),
    tests_for_json: (["tests-for", "crates/cjin/Cargo.toml", "--json"].as_slice(), 0, ZONELESS),
    proven: (["proven", "--level", "zut"].as_slice(), 1, ZONELESS),
    prove_plan: (["prove", "--level", "zut", "--plan", "--full", "--because", "x", "--zone", "store"].as_slice(), 0, STORE_ZONE),
    forget: (["forget", "p:missing", "--because", "x"].as_slice(), 0, ZONELESS),
}
