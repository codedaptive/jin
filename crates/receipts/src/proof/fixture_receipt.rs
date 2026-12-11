use std::collections::BTreeMap;

use serde_json::json;

use crate::build::sign;
use crate::receipt::{CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};

/// A receipt of check `check` for the key `{code, definition: "ab12"}`, for the proof's tests, made by
/// `fixture-build` and signed by it over its given id, so every narrowing without a `build` admits it.
pub(crate) fn fixture_receipt(check: &str, code: &str, platform: &str, started_ms: u64, verdict: Verdict) -> Receipt {
    let id = format!("{check}-{platform}-{started_ms}");
    Receipt {
        signature: Some(sign(&id, "fixture-build")),
        id,
        check: CheckPart {
            id: check.into(),
            kind: "test".into(),
            level: None,
            definition: json!({"command": "cargo test"}),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: code.into(),
            after: code.into(),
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
        build: Some("fixture-build".into()),
    }
}
