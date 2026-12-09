use std::collections::BTreeSet;
use std::fs;

use crate::build_id::this_build;
use receipts::{FailingTest, Verdict};
use serde_json::Value;

use super::publish_receipt::publish_receipt;
use super::run_verb_support_tests::snapshot;
use super::scratch_repo::{Scratch, CHECK};

fn receipt_ids(repo: &Scratch) -> BTreeSet<String> {
    fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect()
}

fn merged_receipts(verdict: Verdict, named_failure: bool) -> (Scratch, String, String) {
    let repo = Scratch::fixture();
    repo.write(".gitignore", "/.jin/\n");
    let older = publish_receipt(&repo.0, CHECK, Verdict::Proven, &[]);
    let dir = repo.0.join("validation/jin/demo");
    let mut receipt = receipts::read_receipt_file(&dir.join(format!("{older}.json"))).unwrap();
    assert!(dir.join(format!("tests-{}.txt", receipt.tests.list)).is_file());
    assert_eq!(fs::read_to_string(dir.join(format!("tests-{}.txt", receipt.tests.list))).unwrap(), "t_alpha\n");
    receipt.time.started_ms += 1;
    receipt.outcome.verdict = verdict;
    if verdict == Verdict::Failed {
        receipt.outcome.exit_code = Some(1);
        receipt.tests.passed = 0;
        receipt.tests.failed = 1;
        if named_failure {
            receipt.tests.failures.push(FailingTest { name: "t_alpha".into(), place: String::new(), message: String::new() });
        }
    }
    let sealed = receipts::seal_receipt_built(receipt, this_build());
    let newer = sealed.receipt.id;
    fs::write(dir.join(format!("{newer}.json")), sealed.text).unwrap();
    assert_eq!(receipt_ids(&repo), BTreeSet::from([older.clone(), newer.clone()]));
    (repo, older, newer)
}

macro_rules! disputed_verb_cases {
    ($( $name:ident: $verb:literal, $named:expr, $expected:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, _, _) = merged_receipts(Verdict::Failed, $named);
                let mut args = vec![$verb];
                if $verb == "proven" {
                    repo.commit("disputed receipts");
                    args.push("HEAD");
                }
                let (code, out, err) = repo.run(&args);
                assert_eq!(code, 5, "{out} {err}");
                assert!(out.contains("disputed"), "{out}");
                if $named { assert!(out.contains("t_alpha"), "{out}"); }
                let last = out.lines().last().unwrap();
                assert!(last.starts_with("next: ") && last.ends_with("ccjin run demo --fresh"), "{out}");
                args.push("--json");
                let (code, out, err) = repo.run(&args);
                assert_eq!(code, 5, "{out} {err}");
                assert!(out.contains("\"verdict\":\"disputed\""), "{out}");
                assert!(out.contains($expected), "{out}");
                assert!(out.contains("\"exit\":5"), "{out}");
            }
        )*
    };
}

disputed_verb_cases! {
    status_disputed_names_failed_test: "status", true, "\"disputed\":[\"t_alpha\"]";
    status_disputed_without_named_failure: "status", false, "\"disputed\":[]";
    proven_disputed_names_failed_test: "proven", true, "\"disputed\":[\"t_alpha\"]";
    proven_disputed_without_named_failure: "proven", false, "\"disputed\":[]";
}

#[test]
fn status_disputed_with_not_counted_receipt_names_no_tests() {
    let (repo, older, _) = merged_receipts(Verdict::Failed, true);
    let dir = repo.0.join("validation/jin/demo");
    let path = dir.join(format!("{older}.json"));
    let receipt = receipts::read_receipt_file(&path).unwrap();
    fs::remove_file(path).unwrap();
    let full = receipts::FullReceipt { receipt, not_counted: true, ..Default::default() };
    let sealed = receipts::seal_full_receipt_built(full, this_build()).unwrap();
    fs::write(dir.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();

    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 5, "{out} {err}");
    let json: Value = serde_json::from_str(&out).unwrap();
    let check = &json["checks"][0];
    assert_eq!(check["verdict"], "disputed", "{out}");
    assert_eq!(check["disputed"], serde_json::json!([]), "{out}");
    assert_eq!(check["tests"], serde_json::json!({"not_counted": true}), "{out}");
}

#[test]
fn run_disputed_does_not_run_or_replace_receipts() {
    let (repo, older, newer) = merged_receipts(Verdict::Failed, true);
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 5, "{out} {err}");
    assert!(out.contains("disputed"), "{out}");
    assert_eq!(receipt_ids(&repo), BTreeSet::from([older, newer]));
}

#[test]
fn run_writes_store_only_failure_beside_other_platform_dispute() {
    let repo = Scratch::fixture();
    repo.write(".gitignore", "/.jin/\n");
    let id = publish_receipt(&repo.0, CHECK, Verdict::Failed, &[]);
    let file = format!("validation/jin/demo/{id}.json");
    let mut receipt = receipts::read_receipt_file(&repo.0.join(&file)).unwrap();
    fs::remove_file(repo.0.join(&file)).unwrap();

    let platform = format!("{}-other", receipts::current_platform());
    receipt.platform = platform.clone();
    receipt.outcome.verdict = Verdict::Proven;
    let proven = receipts::seal_receipt_built(receipt.clone(), this_build());
    repo.write(&format!("validation/jin/demo/{}.json", proven.receipt.id), &proven.text);
    receipt.time.started_ms += 1;
    receipt.outcome.verdict = Verdict::Failed;
    receipt.outcome.exit_code = Some(1);
    receipt.tests.passed = 0;
    receipt.tests.failed = 1;
    receipt.tests.failures.push(FailingTest { name: "t_alpha".into(), place: String::new(), message: String::new() });
    let failed = receipts::seal_receipt_built(receipt, this_build());
    repo.write(&format!("validation/jin/demo/{}.json", failed.receipt.id), &failed.text);

    let before = snapshot(&repo.0.join(".jin/receipts"));
    // The check names no platforms, so only `--anywhere` lets the other platform's dispute take part (spec s6, s8).
    let (code, out, err) = repo.run(&["run", "--json", "--anywhere"]);
    assert_eq!(code, 1, "{out} {err}");
    let json: Value = serde_json::from_str(&out).unwrap();
    let check = &json["checks"][0];
    assert_eq!(check["verdict"], "failed", "{out}");
    assert_eq!(check["receipt"], id, "{out}");
    assert_eq!(check["receipt_file"], file, "{out}");
    assert_eq!(check["disputed"], serde_json::json!(["t_alpha"]), "{out}");
    assert_eq!(check["reason"], format!("t_alpha passed and failed on this code  receipts {} (proven, {platform}), {} (failed, {platform}) disagree on this code", proven.receipt.id, failed.receipt.id), "{out}");
    assert!(repo.0.join(&file).is_file(), "{out} {err}");
    assert_eq!(snapshot(&repo.0.join(".jin/receipts")), before);
}

#[test]
fn fresh_run_settles_dispute_and_later_answers_remember_it() {
    let (repo, older, newer) = merged_receipts(Verdict::Failed, true);
    let (code, out, err) = repo.run(&["run", "--fresh"]);
    assert_eq!(code, 0, "{out} {err}");
    let ids = receipt_ids(&repo);
    // The new receipt names them in `replaces`; same-key valid receipts stay (spec s7).
    let id = ids.iter().find(|id| *id != &older && *id != &newer).unwrap();
    let json: Value = serde_json::from_slice(&fs::read(repo.0.join(format!("validation/jin/demo/{id}.json"))).unwrap()).unwrap();
    assert!(json["replaces"].is_array(), "{json}");
    let replaces = json["replaces"].as_array().unwrap();
    assert_eq!(replaces.len(), 2, "{json}");
    assert!(replaces.contains(&Value::String(older.clone())) && replaces.contains(&Value::String(newer.clone())), "{json}");
    let settles = json["settles"].as_array().unwrap();
    assert_eq!(settles.len(), 2, "{json}");
    assert!(settles.contains(&Value::String(older.clone())) && settles.contains(&Value::String(newer.clone())), "{json}");
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("once disputed"), "{out}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("\"replaces\":["), "{out}");
    let json: Value = serde_json::from_str(&out).unwrap();
    let replaces = json["checks"][0]["replaces"].as_array().unwrap();
    assert_eq!(replaces.len(), 2, "{json}");
    assert!(replaces.contains(&Value::String(older.clone())) && replaces.contains(&Value::String(newer.clone())), "{json}");
    let settles = json["checks"][0]["settles"].as_array().unwrap();
    assert_eq!(settles.len(), 2, "{json}");
    assert!(settles.contains(&Value::String(older)) && settles.contains(&Value::String(newer)), "{json}");
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains("once disputed"), "{out}");
}

#[test]
fn run_answering_from_agreeing_receipts_uses_newer() {
    let (repo, _, newer) = merged_receipts(Verdict::Proven, false);
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(out.contains(&newer), "{out}");
    assert!(repo.0.join(format!("validation/jin/demo/{newer}.json")).is_file());
}
