use std::collections::BTreeMap;

use serde_json::json;

use crate::receipt::{CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};

/// A receipt with `fixture_key` and no covered files recorded, for the lookup's tests.
pub(in crate::lookup) fn fixture_receipt(id: &str, platform: &str, started_ms: u64, verdict: Verdict) -> Receipt {
    Receipt {
        id: id.into(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: None,
            definition: json!({"command": "cargo test"}),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "c0de".into(),
            cover: "whole".into(),
            paths: Vec::new(),
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            outside: Vec::new(),
            ..Default::default()
        },
        platform: platform.into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: None },
        tests: TestsPart {
            passed: 0,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "00".into(),
            earlier_list: None,
            missing: Vec::new(),
        },
        flaky: Vec::new(),
        selection: "all".into(),
        reach: None,
        only: None,
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None, other_load: None },
        durations: None,
        log: LogPart { chars: 0, hash: "00".into() },
        build: None,
        signature: None,
    }
}
