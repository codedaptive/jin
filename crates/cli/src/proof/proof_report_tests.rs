use std::collections::BTreeMap;

use receipts::{
    Answer, CheckPart, CheckProof, CodePart, Dispute, LogPart, Narrowing, Outcome, Receipt, ReceiptKey, SignatureStatus,
    SignedStanding, Standing, TestsPart, TimePart,
};

use super::proof_report;
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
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
        ..Default::default()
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

/// The failed receipt `fedcba9876543210` of `receipt(false)`'s code and platform.
fn failed() -> Receipt {
    Receipt {
        id: "fedcba9876543210".into(),
        outcome: Outcome { verdict: R::Failed, reason: String::new(), exit_code: Some(1) },
        ..receipt(false)
    }
}

/// `signed` with its receipts in dispute, `receipt(false)` and `failed()`, and no other platform failing: as
/// `standing_for_key` gives it, the failure stands on the larger id (their start times are equal), and it neither
/// counts nor answers.
fn disputed(signed: SignedStanding) -> SignedStanding {
    let dispute = Dispute { receipts: vec![receipt(false), failed()] };
    let stood = Answer { receipt: failed(), in_directory: true };
    let standing = Standing { answer: None, receipt: Some(stood), counts: false, dispute: Some(dispute), ..signed.standing };
    SignedStanding { standing, ..signed }
}

/// `disputed`'s dispute on linux-x86_64 beside a failed receipt `5555555555555555` on macos-aarch64, which counts
/// and answers; `signature` is that receipt's.
fn failed_beside(signature: Option<SignatureStatus>) -> (CheckProof, SignedStanding) {
    let other = Receipt { id: "5555555555555555".into(), platform: "macos-aarch64".into(), ..failed() };
    let disputed = disputed(standing(Some(other.clone()), true, signature));
    let stood = Answer { receipt: other.clone(), in_directory: true };
    let standing = Standing { answer: Some(stood.clone()), receipt: Some(stood), counts: true, ..disputed.standing };
    (proof(Some(other)), SignedStanding { standing, ..disputed })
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
    let disputed_over = |names: Vec<String>| CheckReport {
        id: "unit".into(),
        kind: "test".into(),
        level: Some("unit".into()),
        verdict: Verdict::Disputed,
        disputed: names,
        reason: Some(
            "receipts 0123456789abcdef (proven, linux-x86_64), fedcba9876543210 (failed, linux-x86_64) disagree on \
             this code"
                .into(),
        ),
        ..CheckReport::default()
    };
    let failed_beside_dispute = |names: Vec<String>| CheckReport {
        verdict: Verdict::Receipt(R::Failed),
        tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
        receipt: Some("5555555555555555".into()),
        platform: Some("macos-aarch64".into()),
        covers: vec!["src".into()],
        signature: Some("signed".into()),
        reason: Some(
            "t_alpha passed and failed on this code  receipts 0123456789abcdef (proven, linux-x86_64), \
             fedcba9876543210 (failed, linux-x86_64) disagree on this code"
                .into(),
        ),
        ..disputed_over(names)
    };
    let (beside_proof, beside_signed) = failed_beside(Some(SignatureStatus::Valid));
    let unsigned = || Some(SignatureStatus::Unsigned);
    let valid = || Some(SignatureStatus::Valid);
    let alpha = || vec!["t_alpha".to_string()];
    // name, proof, standing, sealed asked, check marked signed, the tests the reads name for a dispute, answer
    let rows = [
        ("unsealed receipt, any run counts", proof(Some(receipt(false))), standing(Some(receipt(false)), true, None), false, false, alpha(), proven()),
        ("sealed receipt, sealed asked", proof(Some(receipt(true))), standing(Some(receipt(true)), true, None), true, false, alpha(), proven()),
        ("unsealed receipt, sealed asked", proof(Some(receipt(false))), standing(Some(receipt(false)), true, None), true, false, alpha(), not_sealed),
        ("no receipt", proof(None), standing(None, false, None), false, false, alpha(), no_receipt.clone()),
        ("no receipt, sealed asked", proof(None), standing(None, false, None), true, false, alpha(), no_receipt),
        ("a fresh check's receipt that does not count", proof(None), standing(Some(receipt(false)), false, None), false, false, alpha(), too_old.clone()),
        ("a counted hung receipt shows as hung", proof(Some(hung())), standing(Some(hung()), true, None), false, false, alpha(), shows_hung),
        ("signed check, unsigned receipt shown", proof(None), standing(Some(receipt(false)), false, unsigned()), false, true, alpha(), not_signed_in_trust),
        ("signed check, validly signed receipt", proof(Some(receipt(false))), standing(Some(receipt(false)), true, valid()), false, true, alpha(), signed_proven),
        ("check not signed, unsigned receipt answers", proof(Some(receipt(false))), standing(Some(receipt(false)), true, unsigned()), false, false, alpha(), proven()),
        ("check not signed, unsigned receipt does not count", proof(None), standing(Some(receipt(false)), false, unsigned()), false, false, alpha(), too_old),
        ("disputed, sealed asked, signed check, reads name t_alpha", proof(Some(receipt(false))), disputed(standing(Some(receipt(false)), true, valid())), true, true, alpha(), disputed_over(alpha())),
        ("disputed, reads name none", proof(Some(receipt(false))), disputed(standing(Some(receipt(false)), true, None)), false, false, Vec::new(), disputed_over(Vec::new())),
        ("a failure on another platform beside a dispute, signed check, reads name t_alpha", beside_proof, beside_signed, false, true, alpha(), failed_beside_dispute(alpha())),
    ];
    // Every field is set today; the base keeps this literal building when receipts adds a field.
    #[allow(clippy::needless_update)]
    let narrowing = Narrowing { here: None, max_age_ms: None, now_ms: 7_200_001, ..Default::default() };
    for (name, proof, signed, sealed, check_signed, names, want) in rows {
        let reads = |_: &Dispute| names.clone();
        assert_eq!(proof_report(&proof, &signed, &narrowing, sealed, check_signed, "main", &reads), want, "{name}");
    }
}
