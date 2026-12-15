//! Freeze the key formats shipped in 2.0.3 and 2.0.4 independently of the writer under test.
use super::*;
use cjin_store::{Batches, Inventories, Observations, SavedRun};

/// Seed a real on-disk recording using the keys written by a released build.
fn recorded(cargo_prefix: &str, complete: bool) -> (Fixture, Vec<String>) {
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
                caller: "cjin", imports: &[], group: None, output: "", platform: &platform,
            }).unwrap());
        }
    }
    if complete {
        db.set_recorded(&platform, ids.len() as i64).unwrap();
    }
    (fixture, ids)
}

#[test]
fn incomplete_203_recording_explains_only_reopened_cargo_tests() {
    let (fixture, _) = recorded("", false);
    let refused = fixture.run(&["prove", "--plan"], 3);
    assert!(refused["refusal"].as_str().unwrap().contains("incomplete"));
    let plan = fixture.run(&["prove", "--record", "--plan"], 0);
    assert_eq!(plan["answered"], 1);
    assert_eq!(plan["remaining"], 2);
    assert_eq!(plan["findings"].as_array().unwrap().len(), 1);
    assert!(plan["findings"][0].as_str().unwrap().contains("build inputs"));
    assert!(plan["findings"][0].as_str().unwrap().contains("Reopened 2 tests."));
    assert_eq!(plan["tests"][0]["test"], "p:tests/test_x.py::one");
}

#[test]
fn a_204_recording_keeps_the_same_cargo_and_python_results() {
    for complete in [false, true] {
        let (fixture, ids) = recorded("cargo-v3:", complete);
        for args in [&["prove", "--record"][..], &["prove"][..]] {
            let report = fixture.run(args, 0);
            assert_eq!(report["ran"], 0);
            assert_eq!(report["answered"], 3);
            assert_eq!(report["findings"], json!([]));
            for (test, id) in report["tests"].as_array().unwrap().iter().zip(&ids) {
                assert_eq!(test["result_id"], *id);
            }
        }
    }
}

#[test]
fn a_version_only_python_registration_reopens_with_an_upgrade_notice() {
    let fixture = Fixture::new();
    fixture.config("[[runner]]\nname='p'\nkind='pytest'\nroots=['tests']");
    let db = fixture.store();
    let platform = cjin_evaluator::platform();
    let rows = [cjin_rows::Row::new(cjin_rows::DECL, "platform", &platform)];
    let test = "p:tests/test_x.py::one";
    db.save_inventory("p:tests", "listing", &rows, &[test.into()], &[]).unwrap();
    let rows = [cjin_rows::Row::new(cjin_rows::DECL, "version:python3 --version", "Python 3.15")];
    db.save_run(&SavedRun {
        test, key: &cjin_rows::registration_key(&rows), rows: &rows, outcome: "pass", duration_ms: 1,
        platform: &platform, caller: "cjin", imports: &[], group: None, output: "",
    }).unwrap();
    let plan = fixture.run(&["prove", "--record", "--plan"], 0);
    assert_eq!(plan["remaining"], 1);
    assert!(plan["findings"].to_string().contains("Python environment fingerprint"));
}

#[cfg(unix)]
#[test]
fn a_changed_fingerprint_reopens_every_case_of_only_that_runner() {
    let fixture = Fixture::new();
    fixture.pytest(2, "pass");
    let python = fixture.0.join("runner");
    let other = fixture.0.join("other");
    fs::copy(&python, &other).unwrap();
    let config = fs::read_to_string(fixture.0.join("jin.toml")).unwrap();
    fixture.config(&format!("{config}\n[[runner]]\nname='other'\nkind='pytest'\nroots=['sample']\nprogram={other:?}"));
    assert_eq!(fixture.run(&["prove", "--record"], 0)["ran"], 4);
    let original = fs::read_to_string(&python).unwrap();
    fs::write(&python, original.replace("\"0\" * 64", "\"1\" * 64")).unwrap();
    let refused = fixture.run(&["prove"], 3);
    assert_eq!(refused["answered"], 2);
    assert_eq!(refused["remaining"], 2);
    assert!(refused["refusal"].as_str().unwrap().contains("python:p changed"));
    let fresh = fixture.run(&["prove", "--tool-changed", "--because", "package changed"], 0);
    assert_eq!(fresh["ran"], 2);
    for case in fresh["tests"].as_array().unwrap() {
        assert_eq!(case["answered"], case["test"].as_str().unwrap().starts_with("other:"));
    }
}
