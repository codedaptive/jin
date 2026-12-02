//! Test fixture for the record module: a receipt.
use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart, Verdict};

/// A sealed-looking receipt of check `unit` with the given verdict, reason, wall seconds and log length.
// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
pub(super) fn receipt(verdict: Verdict, reason: &str, wall_seconds: f64, log_chars: u64) -> Receipt {
    Receipt {
        id: "0123456789abcdef".into(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: Some("unit".into()),
            definition: Default::default(),
            definition_hash: "ab12".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "c0de".into(),
            cover: "declared".into(),
            paths: vec!["src".into()],
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            ..Default::default()
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict, reason: reason.into(), exit_code: None },
        tests: TestsPart {
            passed: 3,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "aa".into(),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart { started_ms: 1, wall_seconds, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: log_chars, hash: "00".into() },
        ..Default::default()
    }
}
