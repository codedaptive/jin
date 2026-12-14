//! Check the gate's entire stdout, including anything printed before or after the object.
mod proof;
mod python;
use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command};

struct Fixture(PathBuf);

impl Fixture {
    /// Use the checkout read-only with a private configuration and empty state for each test.
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gate-{}-{n}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let fixture = Self(dir);
        fixture.config("");
        fixture
    }

    fn config(&self, config: &str) {
        fs::write(self.0.join("jin.toml"), config).unwrap();
    }

    fn run(&self, args: &[&str], exit: i32) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_cjin"))
            .env("CJIN_CONFIG", self.0.join("jin.toml"))
            .env("CJIN_STATE_DIR", &self.0)
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|err| panic!("{err}: {out:?}"));
        assert_eq!(value["exit"], exit);
        for key in ["inventory", "answered", "ran", "remaining"] {
            assert!(value[key].is_u64(), "{key}: {value}");
        }
        for key in ["tests", "feedback", "findings"] {
            assert!(value[key].is_array(), "{key}: {value}");
        }
        assert!(value.get("refusal").is_some());
        value
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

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
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    fixture.run(&["prove", "--record"], 0);
    // A tiny stand-in for pytest speaks its listing and single-test protocols.
    let program = fixture.0.join("runner");
    let python = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "/usr/bin/env python3" };
    let writer = cjin_runner_pytest::SCAN_WRITER;
    fs::write(
        &program,
        format!(
            r#"#!{python}
import sys
{writer}
if sys.argv[1:] == ["--version"]:
    print("fixture")
elif "--collect-only" in sys.argv:
    for i in range(1, 62):
        print(f"CJIN_NODE sample.py::test_{{i}}")
    print("CJIN_COUNT 61")
else:
    write_scans(sys.argv[3])
    print("1 passed in 0.01s")
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
    fixture.config(&format!(
        "[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']\nprogram={program:?}"
    ));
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
