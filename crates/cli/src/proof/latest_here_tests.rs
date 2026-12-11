use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, RunScope, StoredReceipt, TestsPart, TimePart, Verdict};

use super::latest_here;

#[allow(clippy::needless_update)]
fn stored(id: &str, started_ms: u64, platform: &str, scope: RunScope, verdict: Verdict) -> StoredReceipt {
    let receipt = Receipt {
        id: id.into(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: None,
            definition: Default::default(),
            definition_hash: "d1".into(),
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
            list: format!("list-{id}"),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart {
            started_ms,
            wall_seconds: 1.0,
            cpu_seconds: 1.0,
            build_seconds: None,
            load: None,
            ..Default::default()
        },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    };
    StoredReceipt { receipt, scope, in_directory: true }
}

#[test]
fn latest_here_selects_the_latest_available_whole_run_on_the_platform() {
    let rows = [
        ("newer other platform", vec![
            stored("here", 100, "macos-aarch64", RunScope::Whole, Verdict::Proven),
            stored("there", 200, "windows-x86_64", RunScope::Whole, Verdict::Proven),
        ], Some("here")),
        ("newer not available", vec![
            stored("before", 100, "macos-aarch64", RunScope::Whole, Verdict::Proven),
            stored("unavailable", 200, "macos-aarch64", RunScope::Whole, Verdict::NotAvailable),
        ], Some("before")),
        ("no check file counts", vec![
            stored("whole", 100, "macos-aarch64", RunScope::Whole, Verdict::Proven),
            stored("local", 200, "macos-aarch64", RunScope::NoCheckFile, Verdict::Proven),
        ], Some("local")),
        ("only another platform", vec![
            stored("there", 200, "windows-x86_64", RunScope::Whole, Verdict::Proven),
        ], None),
        ("only not available", vec![
            stored("unavailable", 200, "macos-aarch64", RunScope::Whole, Verdict::NotAvailable),
        ], None),
        ("no candidates", vec![], None),
    ];
    for (name, candidates, expected) in rows {
        assert_eq!(latest_here(&candidates, "d1", "macos-aarch64").map(|receipt| receipt.id),
            expected.map(str::to_string), "{name}");
    }
}
