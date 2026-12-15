// codechi:test rit
//! Assertions on the public JSON report. Keep the command output in failed assertions.

use super::Repo;
use serde_json::Value;

impl Repo {
    pub fn json(&self, args: &[&str], exit: i32) -> Value {
        self.json_with_env(args, exit, &[])
    }

    /// Set variables on this invocation only, leaving other fixtures untouched.
    pub fn json_with_env(&self, args: &[&str], exit: i32, env: &[(&str, &str)]) -> Value {
        let mut cmd = self.cjin(args);
        cmd.envs(env.iter().copied());
        let out = cmd.arg("--json").output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(exit), "{stdout}{stderr}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {stdout}{stderr}"));
        if matches!(args[0], "prove" | "proven") {
            assert_eq!(report["exit"], exit, "{report}");
        }
        report
    }

    /// Establish a known passing inventory before making the change under test.
    pub fn record(&self, count: usize) -> Value {
        self.commit();
        let report = self.json(&["prove"], 0);
        counts(&report, count, count);
        report
    }

    /// Check the exact set of tests that ran, including the empty set.
    pub fn prove(&self, inventory: usize, ran: &[&str]) -> Value {
        let report = self.json(&["prove"], 0);
        counts(&report, inventory, ran.len());
        for id in ran {
            assert_eq!(test(&report, id)["answered"], false, "{report}");
        }
        report
    }
}

pub(super) fn counts(report: &Value, inventory: usize, ran: usize) {
    assert_eq!(report["inventory"], inventory, "{report}");
    assert_eq!(report["answered"], inventory - ran, "{report}");
    assert_eq!(report["ran"], ran, "{report}");
    assert_eq!(report["remaining"], 0, "{report}");
    assert_eq!(report["tests"].as_array().unwrap().len(), inventory, "{report}");
}

pub(super) fn test<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["tests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["test"] == id)
        .unwrap_or_else(|| panic!("missing {id} in {report}"))
}
