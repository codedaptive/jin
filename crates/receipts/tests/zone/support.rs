use std::collections::BTreeMap;

use receipts::{
    CheckPart, CodePart, LogPart, Outcome, Receipt, RunScope, SealedReceipt, TestsPart, TimePart,
    Verdict, seal_receipt, test_list_hash,
};
use serde_json::json;

pub fn receipt(
    scope: RunScope,
    platform: &str,
    started_ms: u64,
    verdict: Verdict,
) -> (SealedReceipt, RunScope, Vec<String>) {
    let names = vec!["suite::one".to_owned(), "suite::two".to_owned()];
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: Some("unit".into()),
            definition: json!({"command": "test"}),
            definition_hash: "abcd".into(),
        },
        code: CodePart {
            before: "1234".into(),
            after: "1234".into(),
            cover: "whole".into(),
            paths: vec!["src".into()],
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            outside: Vec::new(),
            ..Default::default()
        },
        platform: platform.into(),
        tools: BTreeMap::new(),
        machine: "test-machine".into(),
        outcome: Outcome { verdict, reason: "completed".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 2,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: test_list_hash(&names),
            earlier_list: None,
            missing: Vec::new(),
        },
        flaky: Vec::new(),
        selection: "all".into(),
        reach: None,
        only: None,
        time: TimePart {
            started_ms,
            wall_seconds: 1.0,
            cpu_seconds: 0.5,
            build_seconds: None,
            load: None,
            other_load: None,
        },
        durations: None,
        log: LogPart { chars: 3, hash: "abcd".into() },
        build: None,
        signature: None,
    };
    (seal_receipt(receipt), scope, names)
}
