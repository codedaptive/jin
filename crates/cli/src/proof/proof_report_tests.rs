use std::collections::BTreeMap;

use receipts::{CheckPart, CheckProof, CodePart, LogPart, Outcome, Receipt, ReceiptKey, TestsPart, TimePart};

use super::proof_report;
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

fn receipt(sealed: bool) -> Receipt {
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
            sealed,
        },
        platform: "linux-x86_64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: R::Proven, reason: String::new(), exit_code: Some(0) },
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
        time: TimePart { started_ms: 1, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 0, hash: "00".into() },
    }
}

fn proof(receipt: Option<Receipt>) -> CheckProof {
    CheckProof { check: "unit".into(), key: ReceiptKey { code: "c0de".into(), definition: "ab12".into() }, receipt }
}

fn proven() -> CheckReport {
    CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        verdict: Verdict::Receipt(R::Proven),
        tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
        receipt: Some("0123456789abcdef".into()),
        platform: Some("linux-x86_64".into()),
        covers: vec!["src".into()],
        ..CheckReport::default()
    }
}

#[test]
fn proof_report_answers_from_the_receipt_that_counts() {
    let not_sealed = CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        verdict: Verdict::Unproven,
        reason: Some("receipt 0123456789abcdef is not of a sealed run: tn run --sealed unit".into()),
        ..CheckReport::default()
    };
    let no_receipt = CheckReport { id: "unit".into(), verdict: Verdict::Unproven, ..CheckReport::default() };
    let rows = [
        ("unsealed receipt, any run counts", proof(Some(receipt(false))), false, proven()),
        ("sealed receipt, sealed asked", proof(Some(receipt(true))), true, proven()),
        ("unsealed receipt, sealed asked", proof(Some(receipt(false))), true, not_sealed),
        ("no receipt", proof(None), false, no_receipt.clone()),
        ("no receipt, sealed asked", proof(None), true, no_receipt),
    ];
    for (name, proof, sealed, want) in rows {
        assert_eq!(proof_report(&proof, sealed), want, "{name}");
    }
}
