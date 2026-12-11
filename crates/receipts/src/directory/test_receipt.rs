use std::collections::BTreeMap;

use serde_json::json;

use crate::receipt::{
    seal_receipt, CheckPart, CodePart, LogPart, Outcome, Receipt, SealedReceipt, TestsPart, TimePart, Verdict,
};
use crate::test_names::test_list_hash;

/// A sealed receipt for the directory's and the store's tests, with its test names. Every receipt it makes has
/// the key `{ code: "c0de", definition: "ab12" }`; the check, platform, start time, verdict and names vary.
pub(crate) fn test_receipt(
    check: &str,
    platform: &str,
    started_ms: u64,
    verdict: Verdict,
    names: &[&str],
) -> (SealedReceipt, Vec<String>) {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: check.into(),
            kind: "test".into(),
            level: None,
            definition: json!({"command": "test"}),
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
        machine: "m".into(),
        outcome: Outcome { verdict, reason: "done".into(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 1,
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
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None, other_load: None },
        durations: None,
        log: LogPart { chars: 0, hash: String::new() },
        build: None,
        signature: None,
    };
    (seal_receipt(receipt), names)
}
