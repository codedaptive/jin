// codechi:test rit
//! Freeze the key formats shipped in 2.0.3 and 2.0.4 independently of the writer under test.
use super::*;
use cjin_store::{Inventories, Observations, SavedRun};

/// Seed a real on-disk store using the keys written by a released build.
fn recorded(cargo_prefix: &str) -> (Fixture, Vec<String>) {
    let fixture = Fixture::new();
    fixture.config("[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']\n[[runner]]\nname='p'\nkind='pytest'\nroots=['tests']");
    let platform = cjin_evaluator::platform();
    let rows = [cjin_rows::Row::new(cjin_rows::DECL, "platform", &platform)];
    let key = cjin_rows::registration_key(&rows);
    let db = fixture.store();
    let mut ids = Vec::new();
    for (source, tests, prefix) in [
        ("rs:app", vec!["rs:app/unit/lib::a".into(), "rs:app/test/cases::b".into()], cargo_prefix),
        ("p:tests", vec!["p:tests/test_x.py::one".into()], ""),
    ] {
        db.save_inventory(source, &key, &rows, &tests, &[]).unwrap();
        for test in &tests {
            ids.push(db.save_run(&SavedRun {
                test, key: &format!("{prefix}{key}"), rows: &rows, outcome: "pass", duration_ms: 2,
                caller: "cjin", group: None, output: "", platform: &platform,
            }).unwrap());
        }
    }
    (fixture, ids)
}

#[test]
fn a_203_store_explains_only_reopened_cargo_tests() {
    let (fixture, _) = recorded("");
    let plan = fixture.run(&["prove", "--plan"], 0);
    assert_eq!(plan["answered"], 1);
    assert_eq!(plan["remaining"], 2);
    assert_eq!(plan["findings"].as_array().unwrap().len(), 1);
    assert!(plan["findings"][0].as_str().unwrap().contains("build inputs"));
    assert!(plan["findings"][0].as_str().unwrap().contains("Reopened 2 tests."));
    assert_eq!(plan["tests"][0]["test"], "p:tests/test_x.py::one");
}

#[test]
fn a_204_recording_keeps_the_same_cargo_and_python_results() {
    let (fixture, ids) = recorded("cargo-v3:");
    let report = fixture.run(&["prove"], 0);
    assert_eq!(report["ran"], 0);
    assert_eq!(report["answered"], 3);
    assert_eq!(report["findings"], json!([]));
    for (test, id) in report["tests"].as_array().unwrap().iter().zip(&ids) {
        assert_eq!(test["result_id"], *id);
    }
}
