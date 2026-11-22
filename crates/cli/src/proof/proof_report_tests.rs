use std::collections::BTreeMap;

use receipts::{
    Answer, CheckPart, CheckProof, CodePart, LogPart, Narrowing, Outcome, Receipt, ReceiptKey, SignatureStatus,
    SignedStanding, Standing, TestsPart, TimePart,
};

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

/// Where the check stands: `receipt` stands, counting or not, and answers when it counts and is proven or failed;
/// `signature` is the standing receipt's.
fn standing(receipt: Option<Receipt>, counts: bool, signature: Option<SignatureStatus>) -> SignedStanding {
    let receipt = receipt.map(|receipt| Answer { receipt, in_directory: true });
    let answers = |stood: &Answer| counts && matches!(stood.receipt.outcome.verdict, R::Proven | R::Failed);
    let standing = Standing {
        answer: receipt.clone().filter(answers),
        age_ms: receipt.as_ref().map(|_| 7_200_000),
        receipt,
        counts,
        missing_platforms: Vec::new(),
        dispute: None,
    };
    SignedStanding { standing, signature }
}

fn hung() -> Receipt {
    Receipt { outcome: Outcome { verdict: R::Hung, reason: "time limit".into(), exit_code: None }, ..receipt(false) }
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
    let too_old = CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        verdict: Verdict::Unproven,
        receipt: Some("0123456789abcdef".into()),
        platform: Some("linux-x86_64".into()),
        receipt_verdict: Some(Verdict::Receipt(R::Proven)),
        age_seconds: Some(7200),
        reason: Some(
            "a fresh check counts its receipt only under --max-age: receipt 0123456789abcdef is 2 h old".into(),
        ),
        ..CheckReport::default()
    };
    let shows_hung = CheckReport { verdict: Verdict::Receipt(R::Hung), ..proven() };
    let not_signed_in_trust = CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        verdict: Verdict::Unproven,
        receipt: Some("0123456789abcdef".into()),
        platform: Some("linux-x86_64".into()),
        receipt_verdict: Some(Verdict::Receipt(R::Proven)),
        signature: Some("unsigned".into()),
        reason: Some(
            "receipt 0123456789abcdef has no trusted signature (unsigned): a signed check counts only a receipt signed \
             by a key in validation/tensile.pub at main"
                .into(),
        ),
        ..CheckReport::default()
    };
    let signed_proven = CheckReport { signature: Some("signed".into()), ..proven() };
    let unsigned = || Some(SignatureStatus::Unsigned);
    let valid = || Some(SignatureStatus::Valid);
    // name, proof, standing, sealed asked, check marked signed, answer
    let rows = [
        ("unsealed receipt, any run counts", proof(Some(receipt(false))), standing(Some(receipt(false)), true, None), false, false, proven()),
        ("sealed receipt, sealed asked", proof(Some(receipt(true))), standing(Some(receipt(true)), true, None), true, false, proven()),
        ("unsealed receipt, sealed asked", proof(Some(receipt(false))), standing(Some(receipt(false)), true, None), true, false, not_sealed),
        ("no receipt", proof(None), standing(None, false, None), false, false, no_receipt.clone()),
        ("no receipt, sealed asked", proof(None), standing(None, false, None), true, false, no_receipt),
        ("a fresh check's receipt that does not count", proof(None), standing(Some(receipt(false)), false, None), false, false, too_old.clone()),
        ("a counted hung receipt shows as hung", proof(Some(hung())), standing(Some(hung()), true, None), false, false, shows_hung),
        ("signed check, unsigned receipt shown", proof(None), standing(Some(receipt(false)), false, unsigned()), false, true, not_signed_in_trust),
        ("signed check, validly signed receipt", proof(Some(receipt(false))), standing(Some(receipt(false)), true, valid()), false, true, signed_proven),
        ("check not signed, unsigned receipt answers", proof(Some(receipt(false))), standing(Some(receipt(false)), true, unsigned()), false, false, proven()),
        ("check not signed, unsigned receipt does not count", proof(None), standing(Some(receipt(false)), false, unsigned()), false, false, too_old),
    ];
    let narrowing = Narrowing { here: None, max_age_ms: None, now_ms: 7_200_001 };
    for (name, proof, signed, sealed, check_signed, want) in rows {
        assert_eq!(proof_report(&proof, &signed, &narrowing, sealed, check_signed, "main"), want, "{name}");
    }
}
