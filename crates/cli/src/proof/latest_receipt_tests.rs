use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, RunScope, StoredReceipt, TestsPart, TimePart};

use super::latest_receipt;

fn stored(id: &str, started_ms: u64, definition_hash: &str, scope: RunScope) -> StoredReceipt {
    #[allow(clippy::needless_update)]
    let receipt = Receipt {
        id: id.into(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: None,
            definition: Default::default(),
            definition_hash: definition_hash.into(),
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
        platform: "macos-aarch64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: receipts::Verdict::Proven, reason: String::new(), exit_code: None },
        tests: TestsPart {
            passed: 0,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "00".into(),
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
fn latest_receipt_is_the_newest_whole_run_of_the_definition() {
    let candidates = [
        stored("a1", 100, "d1", RunScope::Whole),
        stored("a2", 300, "d1", RunScope::Failed),
        stored("a3", 200, "d1", RunScope::NoCheckFile),
        stored("a4", 400, "d2", RunScope::Whole),
        stored("b5", 200, "d1", RunScope::Whole),
    ];
    let rows: [(&str, &[StoredReceipt], &str, Option<&str>); 4] = [
        ("a tie in time goes to the larger id; a --failed run never counts", &candidates, "d1", Some("b5")),
        ("another definition", &candidates, "d2", Some("a4")),
        ("no receipt of the definition", &candidates, "d3", None),
        ("no candidates", &[], "d1", None),
    ];
    for (name, candidates, definition, expected) in rows {
        let got = latest_receipt(candidates, definition).map(|stored| stored.receipt.id.as_str());
        assert_eq!(got, expected, "{name}");
    }
}
