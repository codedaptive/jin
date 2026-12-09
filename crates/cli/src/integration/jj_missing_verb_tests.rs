//! In a jj folder whose jj is missing, every verb that stops on the absent-path listing answers not available jj
//! (exit 3); `ccjin checks` with a receipt file it cannot read exits 5 instead (spec s9: 5 before 3), and a
//! problem in a check file read exits 2 before either (2 before 3).
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::child_path::child_path;
use super::scratch_repo::{Scratch, CHECK};

/// Asserts that a check-file problem beside a tracked check file missing from disk, with the absent-path listing
/// failing, answers exit 2 with that problem for status, show, run and init.
pub(super) fn problems_before_failed_listing() {
    let cases: [(&str, &[&str]); 4] = [
        ("status", &["status", "--json"]),
        ("show", &["show", "demo", "--json"]),
        ("run", &["run", "--json"]),
        ("init", &["init", "--no-learn", "--json"]),
    ];
    let mut failed = Vec::new();
    for (name, args) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            if name != "init" {
                repo.write("jin.toml", CHECK);
            }
            repo.write("bad/jin.toml", "name = \"x\"\n");
            repo.write("missing/jin.toml", &CHECK.replace("demo", "missing"));
            repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
            repo.write("tests/test_a.py", "def test_a(): pass\n");
            repo.commit("check files");
            fs::remove_file(repo.0.join("missing/jin.toml")).unwrap();
            fs::create_dir(repo.0.join(".jj")).unwrap();
            let (code, out, err) = repo.run(args);
            if name == "init" {
                assert!(!repo.0.join("jin.toml").exists(), "{name}: jin.toml was written");
            }
            assert_eq!(code, 2, "{name}: stdout={out} stderr={err}");
            let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert!(answer["problems"].as_array().unwrap().iter().any(|p| p["file"] == "bad/jin.toml"), "{name}: {out}");
        });
        if result.is_err() {
            eprintln!("row {name}: FAIL");
            failed.push(name);
        } else {
            eprintln!("row {name}: PASS");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn jj_missing_check_problems_take_precedence() {
    if !child_path("integration::jj_missing_verb_tests::jj_missing_check_problems_take_precedence", false) {
        return;
    }
    problems_before_failed_listing();
}

struct RestorePermissions(std::path::PathBuf);

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

#[test]
fn jj_missing_answers_not_available_for_every_verb() {
    if !child_path("integration::jj_missing_verb_tests::jj_missing_answers_not_available_for_every_verb", false) {
        return;
    }
    assert!(procio::which("jj").is_none());
    assert!(procio::which("git").is_some());
    let present = Scratch::repo();
    present.write("jin.toml", CHECK);
    present.write("src/a.txt", "one\n");
    present.commit("present check");
    fs::create_dir(present.0.join(".jj")).unwrap();

    let nested = Scratch::repo();
    nested.write("jin.toml", CHECK);
    nested.write("sub/jin.toml", &CHECK.replace("demo", "nested"));
    nested.commit("nested check");
    fs::remove_file(nested.0.join("sub/jin.toml")).unwrap();
    fs::create_dir(nested.0.join(".jj")).unwrap();

    let unreadable = Scratch::repo();
    unreadable.write("jin.toml", CHECK);
    unreadable.write("sub/jin.toml", &CHECK.replace("demo", "nested"));
    unreadable.commit("nested check");
    fs::remove_file(unreadable.0.join("sub/jin.toml")).unwrap();
    fs::create_dir(unreadable.0.join(".jj")).unwrap();
    unreadable.write("validation/jin/demo/0123456789abcdef.json", "{}\n");
    let receipt = unreadable.0.join("validation/jin/demo/0123456789abcdef.json");
    let _restore = RestorePermissions(receipt.clone());
    fs::set_permissions(&receipt, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(fs::metadata(&receipt).unwrap().permissions().mode() & 0o777, 0);
    assert_eq!(fs::read(&receipt).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);

    let init = Scratch::repo();
    init.write("jin.toml", CHECK);
    init.commit("top check");
    fs::remove_file(init.0.join("jin.toml")).unwrap();
    fs::create_dir(init.0.join(".jj")).unwrap();

    let cases: [(&str, &Scratch, &[&str]); 7] = [
        ("status", &present, &["status", "--json"]),
        ("show", &present, &["show", "demo", "--json"]),
        ("run", &present, &["run", "--json"]),
        ("learn", &present, &["learn", "--json"]),
        ("checks", &nested, &["checks", "--json"]),
        ("checks unreadable receipt", &unreadable, &["checks", "--json"]),
        ("init", &init, &["init", "--no-learn", "--json"]),
    ];
    let mut failed = Vec::new();
    for (name, repo, args) in cases {
        let result = std::panic::catch_unwind(|| {
            let (code, out, err) = repo.run(args);
            if name == "init" {
                assert!(!repo.0.join("jin.toml").exists(), "{name}: jin.toml was written");
                assert!(!repo.0.join("validation/jin").exists(), "{name}: validation/jin was written");
                assert!(!repo.0.join(".gitattributes").exists(), "{name}: .gitattributes was written");
            }
            let expected = if name == "checks unreadable receipt" { 5 } else { 3 };
            assert_eq!(code, expected, "{name}: stdout={out} stderr={err}");
            if expected == 3 {
                let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
                assert_eq!(answer["error"], "not available", "{name}: {out}");
                assert_eq!(answer["tool"], "jj", "{name}: {out}");
            }
        });
        if result.is_err() {
            eprintln!("row {name}: FAIL");
            failed.push(name);
        } else {
            eprintln!("row {name}: PASS");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
