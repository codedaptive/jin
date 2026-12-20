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

    /// Commit, then the first proof: a full run, which runs every test (none has a result yet) and writes the
    /// receipt the next proofs are taken against.
    pub fn record(&self, count: usize) -> Value {
        self.commit();
        let report = self.full(0);
        counts(&report, count);
        report
    }

    /// A full run, asked for by a person: every test, a stored result answering where it still holds.
    pub fn full(&self, exit: i32) -> Value {
        self.json(&["prove", "--level", "zut", "--full", "--because", "the fixture asks"], exit)
    }

    /// Check the exact set of tests that ran, including the empty set. Only the tests the change needs are reported.
    pub fn prove(&self, ran: &[&str]) -> Value {
        let report = self.json(&["prove"], 0);
        counts(&report, ran.len());
        for id in ran {
            assert_eq!(test(&report, id)["answered"], false, "{report}");
        }
        report
    }
}

/// `ran` tests ran and none is left.
pub(super) fn counts(report: &Value, ran: usize) {
    assert_eq!(report["ran"], ran, "{report}");
    assert_eq!(report["remaining"], 0, "{report}");
}

pub(super) fn test<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["tests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["test"] == id)
        .unwrap_or_else(|| panic!("missing {id} in {report}"))
}

pub(super) fn left_to_run(report: &Value, file: &str, id: &str) {
    assert!(report["refusal"].is_null(), "{report}");
    let row = test(report, id);
    assert_eq!(row["outcome"], "unproven", "{report}");
    assert!(row["result_id"].is_null(), "{report}");
    let said = format!("{file} changed while {id} ran");
    let findings = report["findings"].as_array().unwrap_or_else(|| panic!("{report}"));
    assert_eq!(findings.iter().filter(|line| line.as_str().is_some_and(|line| line.contains(&said))).count(), 1, "{report}");
}
