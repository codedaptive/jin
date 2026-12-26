// codechi:test zit
#![cfg(unix)]

#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::{Command, Output};

const CALLS: [(&str, &[&str]); 3] = [
    ("plan (wiring)", &["prove", "--level", "zut", "--full", "--because", "fixture", "--zone", "z", "--plan"]),
    ("proven (outcome only)", &["proven", "--level", "zut", "--zone", "z"]),
    ("tests-for (outcome only)", &["tests-for", "z/src/lib.rs"]),
];

struct Fixture {
    repo: tempfile::TempDir,
    state: tempfile::TempDir,
    ting: ScratchTing,
}

impl Fixture {
    fn new(locked: bool) -> Self {
        let fixture = Self { repo: tempfile::tempdir().unwrap(), state: tempfile::tempdir().unwrap(), ting: ScratchTing::new() };
        let top = fixture.repo.path();
        fs::create_dir_all(top.join("z/src")).unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::write(top.join(".cargo/config.toml"), "[net]\noffline=true\n").unwrap();
        fs::write(top.join("jin.toml"), "levels=['zut','zit','rit']\n[[runner]]\nname='cargo'\nkind='cargo'\nroots=['z']\n[[zone]]\nname='z'\npaths=['z']\n").unwrap();
        fs::write(top.join(".gitignore"), if locked { "/target/\n/z/target/\n" } else { "/target/\n/z/target/\n/z/Cargo.lock\n" }).unwrap();
        fs::write(top.join("z/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
        fs::write(top.join("z/src/lib.rs"), "// codechi:test zut\n#[test] fn works() { assert_eq!(2 + 2, 4); }\n").unwrap();
        fs::write(top.join("z/Cargo.lock"), "version = 3\n\n[[package]]\nname = \"sample\"\nversion = \"0.1.0\"\n").unwrap();
        fixture.ting.write_wrapper(r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[{"path":"z/src/lib.rs","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/src/lib.rs"],"testLevels":{"z/src/lib.rs":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##, concat!(
            "@echo off\r\n",
            r#"if "%~1"=="--version" goto version"#, "\r\n",
            r#"if "%~1"=="status" goto status"#, "\r\n",
            r#"if "%~1"=="tests" goto tests"#, "\r\n",
            r#"if "%~1"=="affected" goto affected"#, "\r\n",
            "exit /b 2\r\n",
            ":version\r\necho 1.0.1 (fixture)\r\nexit /b 0\r\n",
            ":status\r\n",
            r#"set "top=%~3""#, "\r\n",
            r#"echo {"initialized":true,"projectPath":"%top:\=\\%","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "\r\n",
            "exit /b 0\r\n",
            ":tests\r\n",
            r#"echo {"tests":[{"path":"z/src/lib.rs","level":"zut"}]}"#, "\r\n",
            "exit /b 0\r\n",
            ":affected\r\nmore >nul\r\n",
            r#"echo {"affectedTests":["z/src/lib.rs"],"testLevels":{"z/src/lib.rs":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}"#, "\r\n",
            "exit /b 0\r\n",
        ));
        for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"]] {
            let out = Command::new("git").current_dir(top).args(args).output().unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        }
        let seed = fixture.run(&["prove", "--level", "zut", "--full", "--because", "fixture", "--zone", "z", "--json"]);
        let report: serde_json::Value = serde_json::from_slice(&seed.stdout).unwrap_or_else(|e| panic!("seed JSON: {e}: {seed:?}"));
        assert_eq!(seed.status.code(), Some(0), "seed: {seed:?}");
        assert!(report["ran"].as_u64().is_some_and(|n| n > 0), "seed ran no tests: {report}");
        if !locked {
            fs::remove_file(top.join("z/Cargo.lock")).unwrap();
        }
        assert!(!top.join("target").exists() && !top.join("z/target").exists());
        let warm = fixture.run(&["proven", "--level", "zut", "--zone", "z"]);
        assert_eq!(warm.status.code(), Some(0), "warm-up proven: {warm:?}");
        fixture
    }

    fn run(&self, args: &[&str]) -> Output {
        self.ting.cjin().current_dir(self.repo.path()).env("CJIN_STATE_DIR", self.state.path())
            .env("CARGO", env!("CARGO")).env("GIT_OPTIONAL_LOCKS", "0")
            .env_remove("CARGO_TARGET_DIR").args(args).output().unwrap()
    }
}

fn tree(root: &Path) -> BTreeMap<String, u64> {
    fn add(root: &Path, dir: &Path, out: &mut BTreeMap<String, u64>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            let kind = fs::symlink_metadata(&path).unwrap().file_type();
            let mut hash = DefaultHasher::new();
            if kind.is_symlink() {
                fs::read_link(&path).unwrap().hash(&mut hash);
            } else if kind.is_dir() {
                add(root, &path, out);
            } else {
                fs::read(&path).unwrap().hash(&mut hash);
            }
            out.insert(name, hash.finish() ^ u64::from(kind.is_dir()));
        }
    }
    let mut out = BTreeMap::new();
    add(root, root, &mut out);
    out
}

fn changed(before: &BTreeMap<String, u64>, after: &BTreeMap<String, u64>) -> Vec<String> {
    before.keys().chain(after.keys()).collect::<BTreeSet<_>>().into_iter()
        .filter(|k| before.get(*k) != after.get(*k)).cloned().collect()
}

fn call(fixture: &Fixture, name: &str, args: &[&str]) -> (Option<i32>, String, bool) {
    let top = fixture.repo.path();
    let before = (tree(top), tree(fixture.state.path()));
    let out = fixture.run(args);
    let after = (tree(top), tree(fixture.state.path()));
    let moved = (changed(&before.0, &after.0), changed(&before.1, &after.1));
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let unchanged = moved.0.is_empty() && moved.1.is_empty() && !top.join("target").exists() && !top.join("z/target").exists();
    let shown = format!("{name}: exit={:?}\n{said}\nchanged in repo={:?}\nchanged in state={:?}", out.status.code(), moved.0, moved.1);
    (out.status.code(), shown, unchanged)
}

fn check_calls(fixture: &Fixture, locked: bool) {
    let top = fixture.repo.path();
    let mut failures = Vec::new();
    for (name, args) in CALLS {
        let (exit, shown, unchanged) = call(fixture, name, args);
        let cargo_fault = !name.starts_with("plan") && shown.lines().any(|l| l.starts_with("finding: cargo") || l.contains("cargo metadata"));
        let held = !name.starts_with("plan") || shown.contains("held zone:z zut");
        if exit != Some(0) || !unchanged || cargo_fault || !held || top.join("z/Cargo.lock").exists() != locked {
            failures.push(shown);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn read_only_plan_on_a_stale_cargo_root_builds_nothing() {
    let mut failures = Vec::new();
    for locked in [true, false] {
        let fixture = Fixture::new(locked);
        let lib = fixture.repo.path().join("z/src/lib.rs");
        let mut text = fs::read_to_string(&lib).unwrap();
        text.push_str("#[test] fn more() { assert_eq!(1, 1); }\n");
        fs::write(&lib, text).unwrap();
        let (exit, shown, unchanged) = call(&fixture, &format!("plan (wiring) on a stale root, locked={locked}"), CALLS[0].1);
        let reported = !locked || exit == Some(0) && shown.contains("would run zone:z zut: the tests in z/src/lib.rs") && !shown.contains("held zone:z zut");
        if !reported || !unchanged || fixture.repo.path().join("z/Cargo.lock").exists() != locked {
            failures.push(shown);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn read_only_calls_leave_a_locked_cargo_root_unchanged() {
    check_calls(&Fixture::new(true), true);
}

#[test]
fn read_only_calls_leave_a_lockless_cargo_root_unchanged() {
    check_calls(&Fixture::new(false), false);
}
