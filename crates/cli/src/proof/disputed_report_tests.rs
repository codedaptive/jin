use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, Dispute, LogPart, Outcome, Receipt, TestsPart, TimePart};

use super::disputed_report;
use crate::report::{CheckReport, Verdict};
use receipts::Verdict as R;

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
            passed: 3,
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
fn disputed_report_names_the_tests_and_each_receipt_in_order() {
    let base = CheckReport {
        id: "demo".into(),
        kind: "test".into(),
        receipt: Some("1111111111111111".into()),
        ..CheckReport::default()
    };
    let proven = receipt("1111111111111111", R::Proven, "macos-arm64");
    let failed = receipt("2222222222222222", R::Failed, "macos-arm64");
    let failed_linux = receipt("3333333333333333", R::Failed, "linux-x86_64");
    let mut uncounted = proven.clone();
    uncounted.check.kind = "command".into();
    uncounted.tests = TestsPart::default();
    let rows = [
        (
            "two receipts, one test",
            vec![proven.clone(), failed.clone()],
            vec!["t_alpha".to_string()],
            vec!["t_alpha".to_string()],
            "receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code",
            false,
        ),
        (
            "one receipt not counted, its tests not listed",
            vec![uncounted, failed.clone()],
            vec!["t_alpha".to_string()],
            Vec::new(),
            "receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code",
            true,
        ),
        (
            "dispute order kept, no test named",
            vec![failed, proven, failed_linux],
            Vec::new(),
            Vec::new(),
            "receipts 2222222222222222 (failed, macos-arm64), 1111111111111111 (proven, macos-arm64), \
             3333333333333333 (failed, linux-x86_64) disagree on this code",
            false,
        ),
    ];
    let mut failures = Vec::new();
    for (name, receipts, tests, disputed, reason, not_counted) in rows {
        let expected = CheckReport {
            not_counted,
            id: "demo".into(),
            kind: "test".into(),
            verdict: Verdict::Disputed,
            disputed,
            reason: Some(reason.to_string()),
            ..CheckReport::default()
        };
        let got = disputed_report(base.clone(), &Dispute { receipts }, tests);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
