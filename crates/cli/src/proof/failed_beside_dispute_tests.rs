use std::collections::BTreeMap;

use receipts::{CheckPart, CodePart, Dispute, LogPart, Outcome, Receipt, TestsPart, TimePart};

use super::failed_beside_dispute;
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

/// A row: its name, the report, the dispute, the tests both passed and failed, the disputed tests and reason expected.
type Row<'a> = (&'a str, CheckReport, &'a Dispute, Vec<String>, &'a [&'a str], String);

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

/// The failed answer of receipt 3333333333333333 on linux-x86_64, with `reason`.
fn failed(reason: Option<&str>) -> CheckReport {
    CheckReport {
        id: "demo".into(),
        kind: "test".into(),
        verdict: Verdict::Receipt(R::Failed),
        tests: Some(TestCounts { passed: 2, failed: 1, skipped: 0 }),
        receipt: Some("3333333333333333".into()),
        platform: Some("linux-x86_64".into()),
        covers: vec!["src".into()],
        reason: reason.map(String::from),
        ..CheckReport::default()
    }
}

/// Receipt `id` of a `command` check on macos-arm64 with no test counted.
fn uncounted(id: &str, verdict: R) -> Receipt {
    let mut r = receipt(id, verdict, "macos-arm64");
    r.check.kind = "command".into();
    r.tests = TestsPart { passed: 0, ..r.tests };
    r
}

#[test]
fn failed_beside_dispute_keeps_the_failure_and_names_the_dispute() {
    let counted = Dispute {
        receipts: vec![
            receipt("1111111111111111", R::Proven, "macos-arm64"),
            receipt("2222222222222222", R::Failed, "macos-arm64"),
        ],
    };
    let not_counted = Dispute {
        receipts: vec![uncounted("1111111111111111", R::Proven), receipt("2222222222222222", R::Failed, "macos-arm64")],
    };
    let why = "receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on \
               this code";
    let not_counted_why = "not counted  receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, \
                           macos-arm64) disagree on this code";
    let rows: [Row; 6] = [
        (
            "no reason, one test",
            failed(None),
            &counted,
            vec!["t_alpha".to_string()],
            &["t_alpha"],
            "t_alpha passed and failed on this code  receipts 1111111111111111 (proven, macos-arm64), \
             2222222222222222 (failed, macos-arm64) disagree on this code"
                .to_string(),
        ),
        ("an empty reason, no test", failed(Some("")), &counted, Vec::new(), &[], why.to_string()),
        (
            "a failed build's first errors kept before the tests and the dispute",
            failed(Some("the build failed: error: x")),
            &counted,
            vec!["t_alpha".to_string(), "t_beta".to_string()],
            &["t_alpha", "t_beta"],
            "the build failed: error: x  t_alpha, t_beta passed and failed on this code  receipts 1111111111111111 \
             (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code"
                .to_string(),
        ),
        (
            "a counted failure beside a dispute not counted",
            failed(None),
            &not_counted,
            Vec::new(),
            &[],
            not_counted_why.to_string(),
        ),
        (
            "a counted failure beside a dispute not counted, a test named: none disputed",
            failed(None),
            &not_counted,
            vec!["t_alpha".to_string()],
            &[],
            not_counted_why.to_string(),
        ),
        (
            "a not-counted failure beside a dispute not counted",
            CheckReport { not_counted: true, ..failed(None) },
            &not_counted,
            Vec::new(),
            &[],
            why.to_string(),
        ),
    ];
    let mut failures = Vec::new();
    for (name, report, dispute, tests, disputed, reason) in rows {
        let disputed = disputed.iter().map(|t| t.to_string()).collect();
        let expected = CheckReport { disputed, reason: Some(reason), ..report.clone() };
        let got = failed_beside_dispute(report, dispute, tests);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
