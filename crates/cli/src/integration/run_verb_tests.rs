use std::fs;

use super::run_verb_support_tests::{cargo_repo, invoke, shared_receipt, snapshot, word, FAILING, PASSING};
use super::scratch_repo::Scratch;

#[test]
fn run_verb_failed_check_writes_shared_receipt_and_log() {
    let repo = cargo_repo(FAILING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let receipt = shared_receipt(&repo);
    assert_eq!(receipt.outcome.verdict, receipts::Verdict::Failed, "{out} {err}");
    let log = fs::read(repo.0.join(format!(".tensile/logs/{}.log", receipt.id))).unwrap();
    assert_eq!(String::from_utf8_lossy(&log).chars().count() as u64, receipt.log.chars);
}

#[test]
fn run_verb_failed_selection_keeps_partial_receipt_local() {
    let repo = cargo_repo(FAILING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let shared = snapshot(&repo.0.join("validation/tensile"));
    let local = snapshot(&repo.0.join(".tensile/receipts/demo"));
    repo.write("src/lib.rs", PASSING);
    let (code, out, err) = invoke(&repo, &home, &["run", "demo", "--failed"]);
    assert_eq!(code, 6, "{out} {err}");
    assert_eq!(snapshot(&repo.0.join("validation/tensile")), shared);
    let after = snapshot(&repo.0.join(".tensile/receipts/demo"));
    assert!(after.keys().any(|p| p.extension().is_some_and(|e| e == "json") && !local.contains_key(p)), "{after:?}");
}

#[test]
fn run_verb_reports_gone_test_in_output_and_receipt() {
    let repo = cargo_repo(PASSING);
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    repo.commit("passing receipt");
    repo.write("src/lib.rs", "#[test] fn t_a() {}\n");
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(word(&out, "t_b"), "{out}");
    assert_eq!(shared_receipt(&repo).tests.missing, vec!["t_b"]);
}

#[test]
fn run_verb_adhoc_command_keeps_only_local_receipt() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let (code, out, err) = invoke(&repo, &home, &["run", "--", "sh", "-c", "exit 0"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!repo.0.join("validation/tensile").exists());
    assert!(snapshot(&repo.0.join(".tensile/receipts")).keys().any(|p| p.extension().is_some_and(|e| e == "json")));
}

#[test]
fn run_verb_missing_tool_does_not_publish_shared_receipt() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"sh -c 'exit 0'\"\ntools = [\"tn-zit-no-such-tool\"]\n");
    repo.add("tensile.toml");
    let before = snapshot(&repo.0.join("validation/tensile"));
    let (code, out, err) = invoke(&repo, &home, &["run"]);
    assert_eq!(code, 3, "{out} {err}");
    assert!(word(&out, "tn-zit-no-such-tool"), "{out}");
    assert_eq!(snapshot(&repo.0.join("validation/tensile")), before);
}
