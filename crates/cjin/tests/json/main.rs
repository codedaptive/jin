//! Check the gate's entire stdout, including anything printed before or after the object.
#[cfg(unix)]
mod faults;
#[cfg(target_os = "macos")]
mod runtime_drive;
mod fixture;
use fixture::Fixture;
mod proof;
#[cfg(unix)]
mod products;
mod python;
use serde_json::{json, Value};
use std::{fs, process::Command};

#[test]
fn unrecorded_refusal_gives_the_exact_fix() {
    let value = Fixture::new().run(&["prove"], 3);
    assert_eq!(
        value["refusal"],
        "This repository is not recorded on this machine. ccjin prove --record."
    );
    assert_eq!(value["inventory"], 0);
}

#[test]
fn plain_config_error_and_proven_fault_are_json_exit_four() {
    let fixture = Fixture::new();
    fixture.config("[");
    assert!(fixture.run(&["prove"], 4)["refusal"].as_str().unwrap().contains("jin.toml"));
    let fault = fixture.run(&["proven", "missing-gate-commit"], 4);
    assert!(fault["refusal"]
        .as_str()
        .unwrap()
        .starts_with("missing-gate-commit is not a commit"));
}

#[test]
fn missing_listings_name_every_unproven_source() {
    let fixture = Fixture::new();
    fixture.run(&["prove", "--record"], 0);
    fixture.config("[[runner]]\nname='p'\nkind='pytest'\nroots=['a','b']");
    let value = fixture.run(&["proven"], 1);
    assert_eq!(value["ran"], 0);
    assert_eq!(value["findings"].as_array().unwrap().len(), 2);
    for root in ["p:a", "p:b"] {
        assert!(value["findings"].to_string().contains(root));
    }
}

#[cfg(unix)]
#[test]
fn over_limit_prove_stdout_is_one_json_object_with_exit_five() {
    let fixture = Fixture::new();
    fixture.run(&["prove", "--record"], 0);
    fixture.pytest(61, "pass");
    let plan = fixture.run(&["prove", "--plan"], 0);
    assert_eq!(plan["batches"]["tests"], 61);
    assert_eq!(plan["ran"], 0);
    assert_eq!(plan["remaining"], 61);
    assert_eq!(plan["batches"]["count"], 2);
    assert_eq!(plan["batches"]["files"], json!({"new test": 61}));
    assert_eq!(plan["tests"][0]["why"], json!(["new test"]));
    fixture.seed_batch(&plan);
    let value = fixture.run(&["prove"], 5);
    assert_eq!(value["answered"], 50);
    assert_eq!(value["ran"], 10);
    assert_eq!(value["remaining"], 1);
    assert_eq!(value["batches"]["tests"], 11);
    assert_eq!(value["batches"]["count"], 2);
    assert_eq!(value["batches"]["files"], json!({"Cargo.toml": 10, "new test": 1}));
    assert!(value["batches"]["minutes"].is_number());
    assert_eq!(value["tests"][50]["why"], json!(["Cargo.toml"]));
    assert_eq!(value["tests"][60]["outcome"], "unproven");
    assert_eq!(value["tests"][60]["why"], json!(["new test"]));
    let last = fixture.run(&["prove"], 0);
    assert_eq!(last["answered"], 60);
    assert_eq!(last["ran"], 1);
    assert_eq!(last["remaining"], 0);
    assert_eq!(last["batches"]["tests"], 1);
    assert_eq!(last["batches"]["count"], 1);
    assert_eq!(last["batches"]["files"], json!({"new test": 1}));
}

mod upgrade;
#[cfg(unix)]
mod recording;
