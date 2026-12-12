use std::collections::BTreeMap;

use receipts::{
    standing_for_key, Answer, CheckPart, CheckRules, CodePart, Dispute, Here, LogPart, Narrowing, Outcome, Receipt,
    ReceiptKey, Standing, TestsPart, TimePart,
};

use super::standing_report;
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

#[allow(clippy::needless_update)]
fn receipt(verdict: R) -> Receipt {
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

fn stood(verdict: R, in_directory: bool) -> Option<Answer> {
    Some(Answer { receipt: receipt(verdict), in_directory })
}

fn standing(answer: Option<Answer>, receipt: Option<Answer>, counts: bool, age_ms: u64) -> Standing {
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let mut standing = standing_for_key(&[], &key, &CheckRules::default(), &Narrowing::default());
    standing.age_ms = receipt.as_ref().map(|_| age_ms);
    standing.answer = answer;
    standing.receipt = receipt;
    standing.counts = counts;
    standing
}

#[allow(clippy::needless_update)]
fn asked(here: bool, max_age_ms: Option<u64>) -> Narrowing {
    let here = here.then(|| Here { platform: "linux-x86_64".into(), tools: BTreeMap::new() });
    Narrowing { here, max_age_ms, now_ms: 10_000_000, ..Default::default() }
}

fn base() -> CheckReport {
    CheckReport { id: "unit".into(), kind: "test".into(), ..CheckReport::default() }
}

fn unproven(reason: &str) -> CheckReport {
    CheckReport { verdict: Verdict::Unproven, reason: Some(reason.into()), ..base() }
}

fn proven() -> CheckReport {
    CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
        receipt: Some("1111111111111111".into()),
        platform: Some("macos-aarch64".into()),
        covers: vec!["src".into()],
        ..base()
    }
}

fn named(reason: &str) -> CheckReport {
    CheckReport {
        receipt: Some("1111111111111111".into()),
        platform: Some("macos-aarch64".into()),
        ..unproven(reason)
    }
}

#[test]
fn standing_report_answers_where_the_standing_decides() {
    let proven_counts = standing(stood(R::Proven, true), stood(R::Proven, true), true, 45_000);
    let too_old = standing(None, stood(R::Proven, true), false, 7_200_000);
    let missing = |receipt: Option<Answer>| {
        let mut missing = standing(None, receipt, true, 45_000);
        missing.missing_platforms = vec!["linux-x86_64".into(), "windows-x86_64".into()];
        missing
    };
    let mut disputed = too_old.clone();
    disputed.dispute = Some(Dispute { receipts: vec![receipt(R::Proven)] });
    let rows = vec![
        ("disputed", disputed, asked(true, Some(3_600_000)), None),
        ("answers, nothing narrowed", proven_counts.clone(), asked(false, None), Some(proven())),
        ("answers under --here", proven_counts.clone(), asked(true, None), Some(CheckReport { here: true, ..proven() })),
        (
            "answers under --max-age, with its age",
            proven_counts,
            asked(false, Some(3_600_000)),
            Some(CheckReport { age_seconds: Some(45), ..proven() }),
        ),
        (
            "answers from the store only",
            standing(stood(R::Proven, false), stood(R::Proven, false), true, 45_000),
            asked(false, None),
            Some(CheckReport {
                in_store_only: true,
                ..named(
                    "receipt 1111111111111111 is in this folder's store only: ccjin run writes it into validation/jin/",
                )
            }),
        ),
        (
            "fresh, no --max-age",
            too_old.clone(),
            asked(false, None),
            Some(CheckReport {
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                age_seconds: Some(7200),
                ..named("a fresh check counts its receipt only under --max-age: receipt 1111111111111111 is 2 h old")
            }),
        ),
        (
            "fresh, older than --max-age",
            too_old,
            asked(false, Some(3_600_000)),
            Some(CheckReport {
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                age_seconds: Some(7200),
                ..named("receipt 1111111111111111 is 2 h old, older than --max-age 1 h")
            }),
        ),
        (
            "a named platform without proof, no receipt stands",
            missing(None),
            asked(false, None),
            Some(CheckReport {
                owed: vec!["linux-x86_64".into(), "windows-x86_64".into()],
                ..unproven(
                    "no proof from linux-x86_64, windows-x86_64: each platform the check names needs its own receipt",
                )
            }),
        ),
        (
            "a named platform without proof, a broken receipt stands",
            missing(stood(R::Broken, true)),
            asked(false, None),
            Some(CheckReport {
                owed: vec!["linux-x86_64".into(), "windows-x86_64".into()],
                ..named(
                    "no proof from linux-x86_64, windows-x86_64: each platform the check names needs its own receipt",
                )
            }),
        ),
        (
            "nothing made here",
            standing(None, None, false, 0),
            asked(true, None),
            Some(CheckReport {
                here: true,
                ..unproven("no receipt for this code made here (linux-x86_64, with this machine's tool versions)")
            }),
        ),
        (
            "a flaky answer where flaky does not count: no age, no fresh reason",
            standing(stood(R::Flaky, true), stood(R::Flaky, true), false, 45_000),
            asked(false, None),
            Some(CheckReport { verdict: Verdict::Receipt(R::Flaky), ..proven() }),
        ),
        ("no receipt, nothing narrowed", standing(None, None, false, 0), asked(false, None), None),
        ("a hung receipt counts", standing(None, stood(R::Hung, true), true, 45_000), asked(false, None), None),
    ];
    let local_row = (
        "store receipt counts in local mode",
        standing(stood(R::Proven, false), stood(R::Proven, false), true, 45_000),
        asked(false, None),
        Some(proven()),
    );
    for ((name, standing, narrowing, expected), store_stands) in
        rows.into_iter().map(|row| (row, false)).chain([(local_row, true)])
    {
        assert_eq!(standing_report(base(), &standing, &narrowing, store_stands), expected, "{name}");
    }
}
