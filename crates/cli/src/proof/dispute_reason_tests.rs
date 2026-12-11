use std::collections::BTreeMap;

use receipts::Verdict as R;
use receipts::{CheckPart, CodePart, Dispute, LogPart, Outcome, Receipt, TestsPart, TimePart};

use super::dispute_reason;

#[allow(clippy::needless_update)]
fn receipt(id: &str, verdict: R, platform: &str) -> Receipt {
    Receipt {
        id: id.into(),
        check: CheckPart {
            id: "demo".into(),
            kind: "test".into(),
            level: None,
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
        platform: platform.into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 1,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "00".into(),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart {
            started_ms: 1,
            wall_seconds: 1.0,
            cpu_seconds: 1.0,
            build_seconds: None,
            load: None,
            ..Default::default()
        },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    }
}

#[test]
fn dispute_reason_names_each_receipt_in_order_with_its_verdict_and_platform() {
    let proven = receipt("1111111111111111", R::Proven, "macos-arm64");
    let failed = receipt("2222222222222222", R::Failed, "macos-arm64");
    let failed_linux = receipt("3333333333333333", R::Failed, "linux-x86_64");
    let proven_linux = receipt("4444444444444444", R::Proven, "linux-x86_64");
    let rows = [
        (
            vec![proven.clone(), failed.clone()],
            "receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this \
             code",
        ),
        (
            vec![failed, proven, proven_linux, failed_linux],
            "receipts 2222222222222222 (failed, macos-arm64), 1111111111111111 (proven, macos-arm64), \
             4444444444444444 (proven, linux-x86_64), 3333333333333333 (failed, linux-x86_64) disagree on this code",
        ),
    ];
    for (receipts, expected) in rows {
        let dispute = Dispute { receipts };
        assert_eq!(dispute_reason(&dispute), expected, "{:?}", dispute.receipts.iter().map(|r| &r.id).collect::<Vec<_>>());
    }
}
