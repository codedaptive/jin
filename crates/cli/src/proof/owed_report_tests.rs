use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, LogPart, Outcome, Receipt, TestsPart, TimePart};

use super::owed_report;
use crate::report::{CheckReport, FailingTest, Verdict};
use receipts::Verdict as R;

// `flaky`, `reach`, `build` and `signature` are not set here and keep their default; the base also keeps this
// literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn broken() -> Receipt {
    Receipt {
        id: "1111111111111111".into(),
        check: CheckPart {
            id: "unit".into(),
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
        platform: "macos-aarch64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: R::Broken, reason: "no runner".into(), exit_code: None },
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
        time: TimePart { started_ms: 1, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    }
}

fn base() -> CheckReport {
    CheckReport { id: "unit".into(), kind: "test".into(), here: true, ..CheckReport::default() }
}

#[test]
fn owed_report_names_each_owed_platform() {
    let shown = broken();
    let rerun = |name: &str, place: &str, message: &str| receipts::FailingTest {
        name: name.into(),
        place: place.into(),
        message: message.into(),
    };
    let flaky = Receipt {
        flaky: vec![rerun("waits", "src/net.rs:4", "timed out"), rerun("pings", "src/net.rs:9", "")],
        ..broken()
    };
    let rows = [
        (
            "one platform owed, no receipt",
            None,
            vec!["linux-x86_64".to_string()],
            CheckReport {
                verdict: Verdict::Unproven,
                reason: Some("no proof from linux-x86_64: each platform the check names needs its own receipt".into()),
                owed: vec!["linux-x86_64".to_string()],
                ..base()
            },
        ),
        (
            "two platforms owed, a receipt named",
            Some(&shown),
            vec!["linux-x86_64".to_string(), "windows-x86_64".to_string()],
            CheckReport {
                verdict: Verdict::Unproven,
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                reason: Some(
                    "no proof from linux-x86_64, windows-x86_64: each platform the check names needs its own receipt"
                        .into(),
                ),
                owed: vec!["linux-x86_64".to_string(), "windows-x86_64".to_string()],
                ..base()
            },
        ),
        (
            "one platform owed, a receipt with flaky tests",
            Some(&flaky),
            vec!["linux-x86_64".to_string()],
            CheckReport {
                verdict: Verdict::Unproven,
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                reason: Some("no proof from linux-x86_64: each platform the check names needs its own receipt".into()),
                owed: vec!["linux-x86_64".to_string()],
                flaky: vec![
                    FailingTest { name: "waits".into(), place: "src/net.rs:4".into(), message: "timed out".into() },
                    FailingTest { name: "pings".into(), place: "src/net.rs:9".into(), message: String::new() },
                ],
                ..base()
            },
        ),
    ];
    let mut failures = Vec::new();
    for (name, receipt, owed, expected) in rows {
        let got = owed_report(base(), receipt, &owed);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
