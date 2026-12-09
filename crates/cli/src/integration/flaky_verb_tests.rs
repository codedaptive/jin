use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use super::staged_fixture_log::staged_fixture_log;
use receipts::{FailingTest, RunScope, Verdict};
use serde_json::json;

#[test]
fn flaky_verb_answers() {
    let flaky_repo = Scratch::fixture();
    let id = publish_receipt(&flaky_repo.0, CHECK, Verdict::Proven, &[]);
    let path = flaky_repo.0.join(format!("validation/jin/demo/{id}.json"));
    let mut receipt: receipts::Receipt = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(flaky_repo.0.join(".jin")).unwrap();
    receipt.flaky = vec![
        FailingTest { name: "test_alpha".into(), place: "tests/alpha.rs:12".into(), message: "first mismatch".into() },
        FailingTest { name: "test_beta".into(), place: "tests/beta.rs:34".into(), message: "second mismatch".into() },
    ];
    let sealed = receipts::seal_receipt_built(receipt, crate::build_id::this_build());
    let mut store = receipts::open_store(&flaky_repo.0).unwrap();
    let staged = staged_fixture_log(&store, b"log");
    store.publish_staged(
        &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
    ).unwrap();

    let empty_repo = Scratch::fixture();
    publish_receipt(&empty_repo.0, CHECK, Verdict::Proven, &[]);
    let expected = json!([
        {"name": "test_alpha", "place": "tests/alpha.rs:12", "message": "first mismatch"},
        {"name": "test_beta", "place": "tests/beta.rs:34", "message": "second mismatch"}
    ]);
    let cases: [(&str, &Scratch, &[&str], bool, bool); 9] = [
        ("status_json", &flaky_repo, &["status", "--json"], true, false),
        ("status_plain", &flaky_repo, &["status"], false, false),
        ("show_json", &flaky_repo, &["show", "demo", "--json"], true, false),
        ("show_plain", &flaky_repo, &["show", "demo"], false, false),
        ("run_json", &flaky_repo, &["run", "demo", "--json"], true, false),
        ("run_plain", &flaky_repo, &["run", "demo"], false, false),
        ("status_empty_json", &empty_repo, &["status", "--json"], true, true),
        ("show_empty_json", &empty_repo, &["show", "demo", "--json"], true, true),
        ("run_empty_json", &empty_repo, &["run", "demo", "--json"], true, true),
    ];
    let mut failed = Vec::new();
    for (name, repo, args, is_json, empty) in cases {
        let result = std::panic::catch_unwind(|| {
            let (code, out, err) = repo.run(args);
            assert_eq!(code, 0, "{name}: {out} {err}");
            if is_json {
                let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                let (section, verdict) = if args[0] != "show" {
                    (&value["checks"][0], &value["checks"][0]["verdict"])
                } else {
                    (&value["tests"], &value["verdict"])
                };
                assert_eq!(verdict, "proven", "{name}: {out}");
                assert_eq!(section["flaky"], if empty { json!([]) } else { expected.clone() }, "{name}: {out}");
                assert!(out.contains("\"failures\":[],\"flaky\":"), "{name}: {out}");
            } else {
                let lines: Vec<_> = out.lines().collect();
                let flaky_lines = if args[0] != "show" {
                    let check = lines.iter().position(|line| line.split_whitespace().next() == Some("demo")).unwrap();
                    assert!(lines[check].split_whitespace().any(|word| word == "proven"), "{name}: {out}");
                    &lines[check + 1..]
                } else {
                    assert!(lines.iter().any(|line| {
                        let mut words = line.split_whitespace();
                        words.next() == Some("verdict") && words.any(|word| word == "proven")
                    }), "{name}: {out}");
                    &lines[..]
                };
                for (test, place) in [("test_alpha", "tests/alpha.rs:12"), ("test_beta", "tests/beta.rs:34")] {
                    assert!(flaky_lines.iter().any(|line| {
                        line.split_whitespace().next() == Some("flaky") && line.contains(test) && line.contains(place)
                    }), "{name}: {out}");
                }
            }
        });
        if result.is_err() {
            failed.push(name);
        }
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
