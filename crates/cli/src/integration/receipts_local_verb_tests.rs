use std::fs;

use super::scratch_repo::{Scratch, CHECK};

const LOCAL: &str = "receipts = \"local\"\n[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\n";

fn fixture() -> Scratch {
    let repo = Scratch::repo();
    repo.write("jin.toml", LOCAL);
    repo.write(".gitignore", "/.jin/\n");
    repo.write("src/a.txt", "one\n");
    repo.commit("fixture");
    repo
}

fn run_ok(repo: &Scratch, args: &[&str]) -> String {
    let (code, out, err) = repo.run(args);
    assert_eq!(code, 0, "{args:?}: {out} {err}");
    out
}

#[test]
fn local_run_records_one_platform_line_and_answers_from_store() {
    let repo = fixture();
    run_ok(&repo, &["run"]);
    let dir = repo.0.join("validation/jin/demo");
    let files: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(files, ["runs.log"]);
    let path = dir.join("runs.log");
    let log = fs::read_to_string(&path).unwrap();
    let lines: Vec<_> = log.lines().collect();
    assert_eq!(lines.len(), 1, "{log}");
    let fields: Vec<_> = lines[0].split(' ').collect();
    assert!(fields.len() == 10 || fields.len() == 12, "{log}");
    let time = fields[0].as_bytes();
    assert_eq!(time.len(), 20, "{log}");
    for (i, b) in time.iter().enumerate() {
        let expected = match i { 4 | 7 => Some(b'-'), 10 => Some(b'T'), 13 | 16 => Some(b':'), 19 => Some(b'Z'), _ => None };
        assert!(expected.map_or(b.is_ascii_digit(), |v| *b == v), "{log}");
    }
    assert!(!fields[1].is_empty(), "{log}");
    assert_eq!(fields[2], "proven", "{log}");
    let rest = if fields[3] == "tests=uncounted" { 4 } else {
        for (field, prefix) in fields[3..6].iter().zip(["passed=", "failed=", "skipped="]) {
            assert!(field.strip_prefix(prefix).is_some_and(|v| v.parse::<u64>().is_ok()), "{log}");
        }
        6
    };
    for (field, prefix) in fields[rest..rest + 2].iter().zip(["wall=", "cpu="]) {
        assert!(field.strip_prefix(prefix).is_some_and(|v| v == "-" || v.parse::<f64>().is_ok()), "{log}");
    }
    let hash = fields[rest + 2].strip_prefix("code=").unwrap();
    assert!(hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()), "{log}");
    let commit = fields[rest + 3].strip_prefix("commit=").unwrap();
    assert_eq!(commit, repo.head(), "{log}");
    let version = fields[rest + 4].strip_prefix("ccjin=").unwrap();
    assert_eq!(version.split('.').count(), 3, "{log}");
    assert!(fields[rest + 5].strip_prefix("receipt=").is_some_and(|v| !v.is_empty()), "{log}");
    let out = run_ok(&repo, &["run", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["checks"][0]["answered"], true, "{out}");
    assert_eq!(fs::read_to_string(&path).unwrap(), log);
    run_ok(&repo, &["run", "--fresh"]);
    assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 1);
}

#[test]
fn local_status_uses_store_proof() {
    let repo = fixture();
    run_ok(&repo, &["run"]);
    let out = run_ok(&repo, &["status", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["checks"][0]["id"], "demo", "{out}");
    assert_eq!(value["checks"][0]["verdict"], "proven", "{out}");
    assert_eq!(value["checks"][0]["in_store_only"], false, "{out}");
}

#[test]
fn local_proven_depends_on_this_clones_store() {
    let repo = fixture();
    run_ok(&repo, &["run"]);
    let out = run_ok(&repo, &["proven", "HEAD"]);
    assert!(out.lines().any(|line| line.contains("demo") && line.ends_with("local proof")), "{out}");
    let out = run_ok(&repo, &["proven", "HEAD", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["checks"][0]["proof"], "local", "{out}");
    let clone = repo.0.join("clone");
    let result = repo.git(&["clone", "-q", repo.0.to_str().unwrap(), clone.to_str().unwrap()]);
    assert_eq!(result.code, Some(0), "{result:?}");
    let clone = Scratch(clone);
    let (code, out, err) = clone.run(&["proven", "HEAD"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("unproven"), "{out}");
}

#[test]
fn invalid_top_mode_refuses_run_and_init_without_writes() {
    for args in [&["run"][..], &["init", "--no-learn"][..]] {
        let repo = Scratch::repo();
        repo.write("jin.toml", &format!("receipts = \"nope\"\n{CHECK}"));
        repo.commit("fixture");
        let (code, out, err) = repo.run(args);
        assert_eq!(code, 2, "{args:?}: {out} {err}");
        assert!(!repo.0.join("validation/jin").exists(), "{args:?}");
        assert!(!repo.0.join(".jin/receipts").exists(), "{args:?}");
        assert!(!repo.0.join(".gitattributes").exists(), "{args:?}");
    }
}

#[test]
fn checks_refuses_local_mode_below_top() {
    let repo = Scratch::repo();
    repo.write("sub/jin.toml", LOCAL);
    repo.commit("fixture");
    let (code, out, err) = repo.run(&["checks"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(out.contains("sub/jin.toml") && out.contains("receipts"), "{out}");
}

#[test]
fn checks_reports_bad_run_log_and_union_note() {
    let repo = fixture();
    repo.write("validation/jin/demo/runs.log", "not a run log line\n");
    let (code, out, err) = repo.run(&["checks"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(out.contains("validation/jin/demo/runs.log:1"), "{out}");
    assert!(out.contains("delete the line; the next run on its platform writes it again"), "{out}");
}

#[cfg(unix)]
fn local_gone(json: bool) {
    let repo = Scratch::repo();
    let pytest = super::fake_pytest::fake_pytest(&repo);
    repo.write("tools/pytest", "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'pytest 9.1.1'; exit; fi\necho 'tests/test_a.py::test_alpha PASSED'\nif grep -q test_beta tests/test_a.py; then echo 'tests/test_a.py::test_beta PASSED'; echo '2 passed in 0.03s'; else echo '1 passed in 0.03s'; fi\n");
    repo.write("jin.toml", &format!(
        "receipts = \"local\"\n[[check]]\nid = \"demo\"\nkind = \"test\"\nrunner = \"pytest\"\ncovers = [\"tests\"]\nrun = {pytest:?}\ntools = []\n"
    ));
    repo.write(".gitignore", "/.jin/\n");
    repo.write("tests/test_a.py", "def test_alpha(): pass\ndef test_beta(): pass\n");
    repo.commit("fixture");
    run_ok(&repo, &["run"]);
    repo.write("tests/test_a.py", "def test_alpha(): pass\n");
    let out = run_ok(&repo, if json { &["run", "--json"] } else { &["run"] });
    if json {
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["checks"][0]["gone"], serde_json::json!(["tests/test_a.py::test_beta"]), "{out}");
    } else {
        assert!(out.lines().any(|line| line == "  gone since the last run: tests/test_a.py::test_beta"), "{out}");
    }
}

#[cfg(unix)]
macro_rules! local_gone_cases {
    ($( $name:ident: $json:expr; )*) => { $(
        #[test]
        fn $name() { local_gone($json); }
    )* };
}
#[cfg(unix)]
local_gone_cases! {
    local_run_names_gone_test_plain: false;
    local_run_names_gone_test_json: true;
}

fn local_checks_note(check_location: &str, json: bool) {
    let repo = Scratch::repo();
    repo.write("jin.toml", if check_location == "top" { LOCAL } else { "receipts = \"local\"\n" });
    if check_location == "sub" { repo.write("sub/jin.toml", CHECK); }
    repo.commit("fixture");
    let (code, out, err) = repo.run(if json { &["checks", "--json"] } else { &["checks"] });
    assert_eq!(code, if check_location == "none" { 2 } else { 0 }, "{out} {err}");
    let note = "jin.toml: .gitattributes has no validation/jin/**/runs.log merge=union line: add it after validation/jin/** -diff merge=binary";
    if json {
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        if check_location == "top" {
            assert_eq!(value["checks"][0]["notes"], serde_json::json!([note]), "{out}");
        } else {
            assert_eq!(value["notes"], serde_json::json!([note]), "{out}");
        }
    } else {
        let prefix = if check_location == "top" { "  note: " } else { "note: " };
        assert!(out.lines().any(|line| line == format!("{prefix}{note}")), "{out}");
    }
}

macro_rules! local_checks_note_cases {
    ($( $name:ident: $location:expr, $json:expr; )*) => { $(
        #[test]
        fn $name() { local_checks_note($location, $json); }
    )* };
}
local_checks_note_cases! {
    local_checks_sub_note_plain: "sub", false;
    local_checks_sub_note_json: "sub", true;
    local_checks_no_checks_note_plain: "none", false;
    local_checks_no_checks_note_json: "none", true;
    local_checks_top_note_plain: "top", false;
    local_checks_top_note_json: "top", true;
}

fn init_attributes(local: bool, existing: &str, expected: &str, added: bool) {
    let repo = Scratch::repo();
    repo.write("jin.toml", if local { LOCAL } else { CHECK });
    if !existing.is_empty() { repo.write(".gitattributes", existing); }
    repo.commit("fixture");
    let out = run_ok(&repo, &["init", "--no-learn"]);
    assert_eq!(fs::read_to_string(repo.0.join(".gitattributes")).unwrap(), expected);
    if added {
        assert!(out.lines().any(|line| line == "added validation/jin/**/runs.log merge=union to .gitattributes"), "{out}");
    }
}

macro_rules! init_cases {
    ($( $name:ident: $local:expr, $existing:expr, $expected:expr, $added:expr; )*) => { $(
        #[test]
        fn $name() { init_attributes($local, $existing, $expected, $added); }
    )* };
}
init_cases! {
    init_local_adds_both_lines: true, "", "validation/jin/** -diff merge=binary\nvalidation/jin/**/runs.log merge=union\n", true;
    init_local_adds_union_after_existing_receipts_line: true, "validation/jin/** -diff merge=binary\n", "validation/jin/** -diff merge=binary\nvalidation/jin/**/runs.log merge=union\n", true;
    init_shared_does_not_add_union: false, "", "validation/jin/** -diff merge=binary\n", false;
}

fn init_left_out_top_mode(mode: &str, expected_code: u8, expected_attributes: Option<&str>) {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!("receipts = \"{mode}\"\n{CHECK}"));
    repo.write("pyproject.toml", "[tool.pytest.ini_options]\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.commit("init fixture");
    let sparse = repo.git(&["sparse-checkout", "set", "--no-cone", "/pyproject.toml", "/tests/"]);
    assert_eq!(sparse.code, Some(0), "{mode}: {sparse:?}");
    assert!(!repo.0.join("jin.toml").exists(), "{mode}");
    let (code, out, err) = repo.run(&["init", "--no-learn"]);
    assert_eq!(code, expected_code, "{mode}: {out} {err}");
    assert!(!repo.0.join("jin.toml").exists(), "{mode}: {out} {err}");
    match expected_attributes {
        Some(expected) => assert_eq!(fs::read_to_string(repo.0.join(".gitattributes")).unwrap(), expected, "{mode}"),
        None => {
            assert!(!repo.0.join(".gitattributes").exists(), "{mode}");
            assert!(!repo.0.join("validation/jin").exists(), "{mode}");
        }
    }
}

macro_rules! init_left_out_cases {
    ($( $name:ident: $mode:expr, $code:expr, $attributes:expr; )*) => { $(
        #[test]
        fn $name() { init_left_out_top_mode($mode, $code, $attributes); }
    )* };
}
init_left_out_cases! {
    init_left_out_invalid_mode_refuses_without_writes: "nope", 2, None;
    init_left_out_local_mode_adds_union: "local", 0, Some("validation/jin/** -diff merge=binary\nvalidation/jin/**/runs.log merge=union\n");
}
