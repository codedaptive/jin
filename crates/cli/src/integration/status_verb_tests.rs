use std::fs;

use super::fake_pytest::fake_pytest;
use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use super::staged_fixture_log::staged_fixture_log;
use receipts::Verdict;

macro_rules! store_only_status_case {
    ($name:ident, $args:expr, $json:expr) => {
        #[test]
        fn $name() {
            let repo = Scratch::fixture();
            let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
            fs::remove_file(repo.0.join(format!("validation/jin/demo/{id}.json"))).unwrap();
            let directory = repo.0.join("validation/jin");
            let receipts = repo.0.join(".jin/receipts");
            let before = (super::run_verb_support_tests::snapshot(&directory), super::run_verb_support_tests::snapshot(&receipts));
            let (code, out, err) = repo.run($args);
            assert_eq!(code, 6, "{out} {err}");
            assert_eq!((super::run_verb_support_tests::snapshot(&directory), super::run_verb_support_tests::snapshot(&receipts)), before);
            assert!(!directory.join(format!("demo/{id}.json")).exists());
            let reason = format!("receipt {id} is in this folder's store only: ccjin run writes it into validation/jin/");
            if $json {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                assert_eq!(value["checks"][0]["reason"], reason);
                assert!(out.contains("\"local\":false,\"in_store_only\":true"), "{out}");
            } else {
                assert!(out.lines().any(|line| line == format!("demo  command  unproven  {reason}")), "{out}");
            }
        }
    };
}

store_only_status_case!(status_store_only_plain, &["status"], false);
store_only_status_case!(status_store_only_json, &["status", "--json"], true);

#[test]
fn status_verb_missing_or_untracked_check_file() {
    let mut failures = Vec::new();
    for (untracked, json) in [(false, false), (false, true), (true, false), (true, true)] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            if untracked { repo.write("jin.toml", "not a valid check file"); }
            let args: &[&str] = if json { &["status", "--json"] } else { &["status"] };
            let (code, out, err) = repo.run(args);
            assert_eq!(code, 2, "untracked={untracked} json={json}: {out} {err}");
            let expected = match (untracked, json) {
                (false, false) => concat!("ccjin: no jin.toml here\n",
                    "next: add a jin.toml, or run one command: ccjin run -- <command>\n"),
                (false, true) => concat!("{\"verb\":\"status\",\"error\":\"no jin.toml here\",\"exit\":2,",
                    "\"next\":\"add a jin.toml, or run one command: ccjin run -- <command>\"}\n"),
                (true, false) => concat!("ccjin: jin.toml is not tracked, so ccjin does not read it\n",
                    "next: git add jin.toml, then: ccjin checks\n"),
                (true, true) => concat!("{\"verb\":\"status\",\"error\":\"not tracked\",\"paths\":[\"jin.toml\"],",
                    "\"exit\":2,\"next\":\"git add jin.toml, then: ccjin checks\"}\n"),
            };
            assert_eq!(out, expected, "untracked={untracked} json={json}");
        });
        if result.is_err() { failures.push((untracked, json)); }
    }
    assert!(failures.is_empty(), "failed cases (untracked, json): {failures:?}");
}

#[test]
fn status_names_changed_pytest_python_pin() {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"test\"\nrunner = \"pytest\"\ncovers = [\"tests\"]\nrun = {:?}\ntools = []\n",
        fake_pytest(&repo)
    ));
    repo.write(".gitignore", "/.jin/\n");
    repo.write("tests/test_a.py", "def test_a(): pass\n");
    repo.write(".python-version", "3.12\n");
    repo.commit("fixture");
    let before = repo.git(&["status", "--porcelain", "--", "tests"]);
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(repo.git(&["status", "--porcelain", "--", "tests"]).stdout, before.stdout);
    let path = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap().map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    let id = path.file_stem().unwrap().to_str().unwrap();
    repo.write(".python-version", "3.13\n");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!(".python-version changed since receipt {id}")), "{out} {err}");
}

#[test]
fn status_proven_on_this_code_does_not_change_git_status() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    let before = repo.git(&["status", "--porcelain"]);
    assert_eq!(before.code, Some(0));
    let (code, out, err) = repo.run(&["status"]);
    let after = repo.git(&["status", "--porcelain"]);
    assert_eq!(after.code, Some(0));
    assert_eq!(after.stdout, before.stdout);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id) && out.contains("proven") && out.contains("on this code"), "{out}");
}

#[test]
fn status_names_changed_and_untracked_files() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("src/a.txt", "two\n");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("src/a.txt changed since receipt {id} (proven)")), "{out}");
    assert_eq!(out.lines().last(), Some("next: ccjin run"));
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("\"changed\":[\"src/a.txt\"]") && out.contains("\"exit\":6"), "{out}");
    repo.write("src/b.txt", "new\n");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("src/a.txt") && out.contains("src/b.txt"), "{out}");
}

#[test]
fn status_names_changed_for_overlapping_covers() {
    let repo = Scratch::repo();
    let mut checks = String::new();
    for (id, cover) in [
        ("a", "covers = [\"src/a.txt\"]\n"),
        ("ab", "covers = [\"src/a.txt\", \"src/b.txt\"]\n"),
        ("ac", "covers = [\"src/a.txt\", \"src/c.txt\"]\n"),
        ("b", "covers = [\"src/b.txt\"]\n"),
        ("bc", "covers = [\"src/b.txt\", \"src/c.txt\"]\n"),
        ("c", "covers = [\"src/c.txt\"]\n"),
        ("all", ""),
    ] {
        checks.push_str(&format!("[[check]]\nid = \"{id}\"\nkind = \"command\"\nrun = \"git status\"\n{cover}"));
    }
    repo.write("jin.toml", &checks);
    repo.write(".gitignore", "/.jin/\n");
    for path in ["src/a.txt", "src/b.txt", "src/c.txt"] {
        repo.write(path, "one\n");
    }
    repo.commit("fixture");
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let before: serde_json::Value = serde_json::from_str(&out).unwrap();
    repo.write("src/a.txt", "two\n");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 6, "{out} {err}");
    let after: serde_json::Value = serde_json::from_str(&out).unwrap();
    let before = before["checks"].as_array().unwrap();
    let after = after["checks"].as_array().unwrap();
    assert_eq!(after.len(), 7, "{out}");
    for (id, verdict, changed) in [
        ("a", "unproven", vec!["src/a.txt"]),
        ("ab", "unproven", vec!["src/a.txt"]),
        ("ac", "unproven", vec!["src/a.txt"]),
        ("b", "proven", vec![]),
        ("bc", "proven", vec![]),
        ("c", "proven", vec![]),
        ("all", "unproven", vec!["src/a.txt"]),
    ] {
        let original = before.iter().find(|check| check["id"] == id).unwrap();
        let answer = after.iter().find(|check| check["id"] == id).unwrap();
        assert_eq!(original["verdict"], "proven", "{id}: {out}");
        assert!(original["receipt"].is_string(), "{id}: {out}");
        assert_eq!(answer["verdict"], verdict, "{id}: {out}");
        assert_eq!(answer["changed"], serde_json::json!(changed), "{id}: {out}");
        assert_eq!(answer["receipt"], original["receipt"], "{id}: {out}");
    }
}

#[test]
fn status_rebuilds_deleted_store() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&id), "{out}");
    assert!(repo.0.join(".jin").is_dir());
}

#[test]
fn status_failed_receipt() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Failed, &[]);
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 1, "{out} {err}");
    assert!(out.contains("failed"), "{out}");
}

#[test]
fn status_without_receipt() {
    let repo = Scratch::fixture();
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains("no receipt for this code"), "{out}");
}

#[test]
fn status_reports_gone_tests_without_losing_proof() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Proven, &["t_beta"]);
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("t_beta"), "{out}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("\"gone\":[\"t_beta\"]") && out.contains("\"exit\":0"), "{out}");
}

#[test]
fn status_selects_check_by_id() {
    let repo = Scratch::fixture();
    publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    for (selector, expected) in [("nosuch", 2), ("demo", 0)] {
        let (code, out, err) = repo.run(&["status", selector]);
        assert_eq!(code, expected, "{selector}: {out} {err}");
    }
}

#[test]
fn status_counts_no_receipt_without_a_build_signature() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    let path = repo.0.join(format!("validation/jin/demo/{id}.json"));
    let receipt: receipts::Receipt = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    let unsigned = receipts::seal_receipt(receipts::Receipt { build: None, signature: None, ..receipt });
    let mut store = receipts::open_store(&repo.0).unwrap();
    let staged = staged_fixture_log(&store, b"log");
    store.publish_staged(
        &unsigned, &["t_alpha".to_string()], receipts::RunScope::Whole, staged, &Default::default(),
    ).unwrap();
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.lines().any(|line| line.starts_with("demo  command  unproven")), "{out}");
    assert!(!out.contains(&unsigned.receipt.id), "{out}");
}

#[test]
fn status_names_changed_definition() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    repo.write("jin.toml", &CHECK.replace("git status", "git log"));
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 6, "{out} {err}");
    assert!(out.contains(&format!("definition changed since receipt {id}")), "{out}");
}

fn m2_fixture(platforms: bool, local: bool, foreign: bool, fresh: bool, age_ms: u64, tool: Option<bool>) -> (Scratch, &'static str) {
    let repo = Scratch::repo();
    let current = receipts::current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let mut check = if tool.is_some() {
        "[[check]]\nid = \"demo\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = \"cargo test\"\n".to_string()
    } else {
        CHECK.to_string()
    };
    if platforms {
        check.push_str(&format!("platforms = [\"{current}\", \"{other}\"]\n"));
    }
    if fresh {
        check.push_str("fresh = true\n");
    }
    repo.write("jin.toml", &check);
    repo.write("src/a.txt", "one\n");
    let id = publish_receipt(&repo.0, &check, Verdict::Proven, &[]);
    let path = repo.0.join("validation/jin/demo").join(format!("{id}.json"));
    let mut receipt: receipts::Receipt = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    receipt.time.started_ms = receipts::now_ms() - age_ms;
    if let Some(matching) = tool {
        let version = if matching {
            let output = procio::run(&procio::Cmd {
                args: vec!["--version".into()],
                cwd: Some(repo.0.clone()),
                ..procio::Cmd::new("cargo")
            }).unwrap();
            assert_eq!(output.code, Some(0), "{output:?}");
            String::from_utf8(output.stdout).unwrap().split_whitespace().nth(1).unwrap().to_string()
        } else {
            "0.0.0-not-this-machine".to_string()
        };
        receipt.tools.insert("cargo".to_string(), version);
    }
    for platform in [local.then_some(current.as_str()), foreign.then_some(other)].into_iter().flatten() {
        receipt.platform = platform.to_string();
        let sealed = receipts::seal_receipt_built(receipt.clone(), crate::build_id::this_build());
        let mut store = receipts::open_store(&repo.0).unwrap();
        let staged = staged_fixture_log(&store, b"log");
        store.publish_staged(
            &sealed, &["t_alpha".to_string()], receipts::RunScope::Whole, staged, &Default::default(),
        ).unwrap();
    }
    repo.commit("receipts");
    (repo, other)
}

// Each table row becomes its own libtest case, so a failure does not hide later rows.
macro_rules! m2_cases {
    ($( $name:ident: ($platforms:expr, $local:expr, $foreign:expr, $fresh:expr, $age:expr $(, $tool:expr)?),
        $args:expr, $code:expr, $tokens:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, other) = m2_fixture($platforms, $local, $foreign, $fresh, $age, None $(.or(Some($tool)))?);
                let (code, out, err) = repo.run($args);
                assert_eq!(code, $code, "{out} {err}");
                for token in $tokens {
                    let token = if token == "<other>" { other } else { token };
                    assert!(out.contains(token), "missing {token:?}: {out} {err}");
                }
            }
        )*
    };
}

m2_cases! {
    m2_platform_status_missing: (true, true, false, false, 0), &["status"], 6, ["<other>"];
    m2_platform_proven_missing: (true, true, false, false, 0), &["proven", "HEAD"], 6, ["<other>"];
    m2_platform_status_both: (true, true, true, false, 0), &["status"], 0, [];
    m2_platform_proven_both: (true, true, true, false, 0), &["proven", "HEAD"], 0, [];
    // Status counts only this machine's platform by default; `--here` changes nothing (spec s6, s8).
    m2_here_status_foreign_without_flag: (false, false, true, false, 0), &["status"], 6, ["made here"];
    m2_here_status_foreign: (false, false, true, false, 0), &["status", "--here"], 6, ["made here"];
    m2_here_proven_foreign: (false, false, true, false, 0), &["proven", "HEAD", "--here"], 6, [];
    m2_here_status_local: (false, true, false, false, 0), &["status", "--here"], 0, [];
    m2_here_proven_local: (false, true, false, false, 0), &["proven", "HEAD", "--here"], 0, [];
    m2_here_status_other_tool_version: (false, true, false, false, 0, false), &["status", "--here"], 6, ["made here"];
    m2_here_proven_other_tool_version: (false, true, false, false, 0, false), &["proven", "HEAD", "--here"], 6, ["made here"];
    m2_here_status_local_tool_version: (false, true, false, false, 0, true), &["status", "--here"], 0, [];
    m2_here_proven_local_tool_version: (false, true, false, false, 0, true), &["proven", "HEAD", "--here"], 0, [];
    m2_fresh_status_no_age: (false, true, false, true, 0), &["status"], 6, ["unproven", "--max-age"];
    m2_fresh_proven_no_age: (false, true, false, true, 0), &["proven", "HEAD"], 6, ["unproven", "--max-age"];
    m2_fresh_status_young: (false, true, false, true, 0), &["status", "--max-age", "1h"], 0, [];
    m2_fresh_proven_young: (false, true, false, true, 0), &["proven", "HEAD", "--max-age", "1h"], 0, [];
    m2_fresh_status_equals: (false, true, false, true, 0), &["status", "--max-age=1h"], 0, [];
    m2_fresh_proven_equals: (false, true, false, true, 0), &["proven", "HEAD", "--max-age=1h"], 0, [];
    m2_fresh_status_old: (false, true, false, true, 7_200_000), &["status", "--max-age", "1h"], 6, ["older than --max-age"];
    m2_fresh_proven_old: (false, true, false, true, 7_200_000), &["proven", "HEAD", "--max-age", "1h"], 6, ["older than --max-age"];
    m2_fresh_status_missing_value: (false, true, false, true, 0), &["status", "--max-age"], 2, [];
    m2_fresh_proven_missing_value: (false, true, false, true, 0), &["proven", "HEAD", "--max-age"], 2, [];
    m2_fresh_status_bad_value: (false, true, false, true, 0), &["status", "--max-age", "soon"], 2, [];
    m2_fresh_proven_bad_value: (false, true, false, true, 0), &["proven", "HEAD", "--max-age", "soon"], 2, [];
}

macro_rules! m2_json_cases {
    ($( $name:ident: ($local:expr, $foreign:expr), $args:expr, $here:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, _) = m2_fixture(false, $local, $foreign, true, 0, None);
                let (code, out, err) = repo.run($args);
                assert_eq!(code, 0, "{out} {err}");
                let json: serde_json::Value = serde_json::from_str(&out).unwrap();
                let check = &json["checks"][0];
                assert_eq!(check["id"], "demo", "{out}");
                assert!(check["age_seconds"].is_number(), "{out}");
                assert_eq!(check["here"], $here, "{out}");
            }
        )*
    };
}

m2_json_cases! {
    // Status's answer never carries `here`: counting this machine's receipts is its default, and `--here` changes
    // nothing (spec s6, s8).
    m2_fresh_status_json_has_age_and_no_here: (true, false), &["status", "--json", "--max-age", "1h"], false;
    m2_fresh_status_json_here_local: (true, false), &["status", "--json", "--here", "--max-age", "1h"], false;
}
