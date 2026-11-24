use std::collections::BTreeMap;

use receipts::{
    Answer, CheckPart, CodePart, LogPart, Outcome, Receipt, SignatureStatus, SignedStanding, Standing, TestsPart,
    TimePart,
};

use super::signature_report;
use crate::report::{CheckReport, Verdict};
use receipts::Verdict as R;

// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn receipt() -> Receipt {
    Receipt {
        id: "0123456789abcdef".into(),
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
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: R::Failed, reason: String::new(), exit_code: Some(1) },
        tests: TestsPart {
            passed: 2,
            failed: 1,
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

/// A standing whose shown receipt is `shown` and which `answers` or not, with `signature`.
fn signed(shown: bool, answers: bool, signature: Option<SignatureStatus>) -> SignedStanding {
    let stood = shown.then(|| Answer { receipt: receipt(), in_directory: true });
    SignedStanding {
        standing: Standing {
            answer: stood.clone().filter(|_| answers),
            age_ms: stood.as_ref().map(|_| 5_000),
            receipt: stood,
            counts: answers,
            missing_platforms: Vec::new(),
            dispute: None,
        },
        signature,
    }
}

fn base() -> CheckReport {
    CheckReport { id: "unit".into(), kind: "test".into(), here: true, ..CheckReport::default() }
}

/// Unproven over `base()`, naming the receipt, its failed verdict and `word`, with `reason`.
fn unproven(word: &str, reason: &str) -> Option<CheckReport> {
    Some(CheckReport {
        verdict: Verdict::Unproven,
        receipt: Some("0123456789abcdef".into()),
        platform: Some("linux-x86_64".into()),
        receipt_verdict: Some(Verdict::Receipt(R::Failed)),
        signature: Some(word.into()),
        reason: Some(reason.into()),
        ..base()
    })
}

#[test]
fn signature_report_answers_only_for_a_shown_receipt_without_a_trusted_signature() {
    let rows = [
        (
            "unsigned",
            signed(true, false, Some(SignatureStatus::Unsigned)),
            unproven(
                "unsigned",
                "receipt 0123456789abcdef has no trusted signature (unsigned): a signed check counts only a receipt \
                 signed by a key in validation/tensile.pub at origin/main",
            ),
        ),
        (
            "bad",
            signed(true, false, Some(SignatureStatus::Bad("no such key".into()))),
            unproven(
                "bad signature: no such key",
                "receipt 0123456789abcdef has no trusted signature (bad signature: no such key): a signed check counts \
                 only a receipt signed by a key in validation/tensile.pub at origin/main",
            ),
        ),
        (
            "untrusted key",
            signed(true, false, Some(SignatureStatus::UntrustedKey)),
            unproven(
                "untrusted key",
                "receipt 0123456789abcdef has no trusted signature (untrusted key): a signed check counts only a \
                 receipt signed by a key in validation/tensile.pub at origin/main",
            ),
        ),
        ("valid", signed(true, false, Some(SignatureStatus::Valid)), None),
        ("no receipt", signed(false, false, Some(SignatureStatus::Unsigned)), None),
        ("an answer present", signed(true, true, Some(SignatureStatus::Unsigned)), None),
    ];
    let mut failures = Vec::new();
    for (name, signed, expected) in rows {
        let got = signature_report(base(), &signed, "origin/main");
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
