use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart};

use super::receipt_report;
use crate::report::{CheckReport, FailingTest, TestCounts, Verdict};
use receipts::Verdict as R;

// `flaky`, `reach`, `build` and `signature` are not set here and keep their default; the base also keeps this
// literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn receipt(verdict: receipts::Verdict, tests: TestsPart) -> Receipt {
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
            paths: vec!["src".into(), "tests".into()],
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            ..Default::default()
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: Some(0) },
        tests,
        selection: "all".into(),
        time: TimePart { started_ms: 1, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    }
}

fn base() -> CheckReport {
    CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        receipt_file: Some("validation/jin/unit/x.json".into()),
        answered: true,
        ran_seconds: Some(7),
        reason: Some("kept".into()),
        missing_tool: Some("cargo".into()),
        changed: vec!["kept.rs".into()],
        receipt_verdict: Some(Verdict::Receipt(R::Broken)),
        local: true,
        ..CheckReport::default()
    }
}

#[test]
fn receipt_report_takes_the_receipts_facts_and_keeps_the_rest() {
    let passed = TestsPart {
        passed: 4,
        failed: 0,
        skipped: 1,
        failures: Vec::new(),
        list: "aa".into(),
        earlier_list: None,
        missing: Vec::new(),
    };
    let failed = TestsPart {
        passed: 2,
        failed: 1,
        skipped: 0,
        failures: vec![receipts::FailingTest {
            name: "adds".into(),
            place: "src/lib.rs:9".into(),
            message: "left 1, right 2".into(),
        }],
        list: "bb".into(),
        earlier_list: Some("aa".into()),
        missing: vec!["subtracts".into()],
    };
    let rerun =
        receipts::FailingTest { name: "waits".into(), place: "src/net.rs:4".into(), message: "timed out".into() };
    let rows = [
        (
            receipt(receipts::Verdict::Proven, passed.clone()),
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 4, failed: 0, skipped: 1 }),
                receipt: Some("0123456789abcdef".into()),
                platform: Some("linux-x86_64".into()),
                covers: vec!["src".into(), "tests".into()],
                ..base()
            },
        ),
        (
            receipt(receipts::Verdict::Failed, failed),
            CheckReport {
                verdict: Verdict::Receipt(R::Failed),
                tests: Some(TestCounts { passed: 2, failed: 1, skipped: 0 }),
                receipt: Some("0123456789abcdef".into()),
                platform: Some("linux-x86_64".into()),
                covers: vec!["src".into(), "tests".into()],
                failures: vec![FailingTest {
                    name: "adds".into(),
                    place: "src/lib.rs:9".into(),
                    message: "left 1, right 2".into(),
                }],
                gone: vec!["subtracts".into()],
                ..base()
            },
        ),
        (
            Receipt { flaky: vec![rerun], ..receipt(receipts::Verdict::Proven, passed) },
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 4, failed: 0, skipped: 1 }),
                receipt: Some("0123456789abcdef".into()),
                platform: Some("linux-x86_64".into()),
                covers: vec!["src".into(), "tests".into()],
                flaky: vec![FailingTest {
                    name: "waits".into(),
                    place: "src/net.rs:4".into(),
                    message: "timed out".into(),
                }],
                ..base()
            },
        ),
        (
            Receipt { check: CheckPart { kind: "command".into(), ..Default::default() }, ..receipt(R::Proven, TestsPart::default()) },
            CheckReport { verdict: Verdict::Receipt(R::Proven), receipt: Some("0123456789abcdef".into()), platform: Some("linux-x86_64".into()), covers: vec!["src".into(), "tests".into()], tests: None, not_counted: true, ..base() },
        ),
        (
            Receipt { check: CheckPart { kind: "measure".into(), ..Default::default() }, ..receipt(R::Proven, TestsPart::default()) },
            CheckReport { verdict: Verdict::Receipt(R::Proven), receipt: Some("0123456789abcdef".into()), platform: Some("linux-x86_64".into()), covers: vec!["src".into(), "tests".into()], tests: None, not_counted: false, ..base() },
        ),
    ];
    for (receipt, expected) in rows {
        assert_eq!(receipt_report(base(), &receipt), expected, "{:?}", receipt.outcome.verdict);
    }
}
