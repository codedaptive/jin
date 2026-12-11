use std::collections::BTreeMap;

use receipts::{
    standing_for_key, Answer, CheckPart, CheckProof, CheckRules, CodePart, Dispute, LogPart, Narrowing, Outcome,
    Receipt, ReceiptKey, Standing, TestsPart, TimePart,
};

use super::proof_report;
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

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
            ..Default::default()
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

fn proof(receipt: Option<Receipt>) -> CheckProof {
    CheckProof { check: "unit".into(), key: ReceiptKey { code: "c0de".into(), definition: "ab12".into() }, receipt }
}

/// Where the check stands: `receipt` stands, counting or not, and answers when it counts and is proven or failed.
fn standing(receipt: Option<Receipt>, counts: bool) -> Standing {
    let receipt = receipt.map(|receipt| Answer { receipt, in_directory: true });
    let answers = |stood: &Answer| counts && matches!(stood.receipt.outcome.verdict, R::Proven | R::Failed);
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let mut standing = standing_for_key(&[], &key, &CheckRules::default(), &Narrowing::default());
    standing.answer = receipt.clone().filter(answers);
    standing.age_ms = receipt.as_ref().map(|_| 7_200_000);
    standing.receipt = receipt;
    standing.counts = counts;
    standing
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

/// `standing` with its receipts in dispute, `receipt(false)` and `failed()`, and no other platform failing: as
/// `standing_for_key` gives it, the failure stands on the larger id (their start times are equal), and it neither
/// counts nor answers.
fn disputed(mut standing: Standing) -> Standing {
    standing.answer = None;
    standing.receipt = Some(Answer { receipt: failed(), in_directory: true });
    standing.counts = false;
    standing.dispute = Some(Dispute { receipts: vec![receipt(false), failed()] });
    standing
}

/// `disputed`'s dispute on linux-x86_64 beside a failed receipt `5555555555555555` on macos-aarch64, which counts
/// and answers.
fn failed_beside() -> (CheckProof, Standing) {
    let other = Receipt { id: "5555555555555555".into(), platform: "macos-aarch64".into(), ..failed() };
    let mut disputed = disputed(standing(Some(other.clone()), true));
    let stood = Answer { receipt: other.clone(), in_directory: true };
    disputed.answer = Some(stood.clone());
    disputed.receipt = Some(stood);
    disputed.counts = true;
    (proof(Some(other)), disputed)
}

fn flaky() -> Receipt {
    Receipt { outcome: Outcome { verdict: R::Flaky, reason: String::new(), exit_code: Some(0) }, ..receipt(false) }
}

/// `flaky()` standing and answering, as `standing_for_key` gives it: it counts only where flaky counts.
fn flaky_answers(counts: bool) -> Standing {
    let mut standing = standing(Some(flaky()), counts);
    standing.answer = standing.receipt.clone();
    standing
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
        reason: Some("receipt 0123456789abcdef is not of a sealed run: ccjin run --sealed unit".into()),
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
        reason: Some(
            "t_alpha passed and failed on this code  receipts 0123456789abcdef (proven, linux-x86_64), \
             fedcba9876543210 (failed, linux-x86_64) disagree on this code"
                .into(),
        ),
        ..disputed_over(names)
    };
    let shows_flaky = |counts: bool| CheckReport { verdict: Verdict::Receipt(R::Flaky), flaky_counts: counts, ..proven() };
    let (beside_proof, beside_standing) = failed_beside();
    let alpha = || vec!["t_alpha".to_string()];
    // name, proof, standing, sealed asked, the tests the reads name for a dispute, answer
    let rows = [
        ("unsealed receipt, any run counts", proof(Some(receipt(false))), standing(Some(receipt(false)), true), false, alpha(), proven()),
        ("sealed receipt, sealed asked", proof(Some(receipt(true))), standing(Some(receipt(true)), true), true, alpha(), proven()),
        ("unsealed receipt, sealed asked, an id to quote",
            CheckProof { check: "a b".into(), ..proof(Some(receipt(false))) },
            standing(Some(receipt(false)), true), true, alpha(), CheckReport {
                id: "a b".into(),
                reason: Some("receipt 0123456789abcdef is not of a sealed run: ccjin run --sealed 'a b'".into()),
                ..not_sealed.clone()
            }),
        ("unsealed receipt, sealed asked", proof(Some(receipt(false))), standing(Some(receipt(false)), true), true, alpha(), not_sealed),
        ("no receipt", proof(None), standing(None, false), false, alpha(), no_receipt.clone()),
        ("no receipt, sealed asked", proof(None), standing(None, false), true, alpha(), no_receipt),
        ("a fresh check's receipt that does not count", proof(None), standing(Some(receipt(false)), false), false, alpha(), too_old),
        ("a flaky receipt where flaky does not count", proof(Some(flaky())), flaky_answers(false), false, alpha(), shows_flaky(false)),
        ("a flaky receipt where flaky counts", proof(Some(flaky())), flaky_answers(true), false, alpha(), shows_flaky(true)),
        ("a flaky receipt the proof stands on with no answer", proof(Some(flaky())), standing(None, true), false, alpha(), CheckReport { kind: String::new(), level: None, ..shows_flaky(false) }),
        ("a counted hung receipt shows as hung", proof(Some(hung())), standing(Some(hung()), true), false, alpha(), shows_hung),
        ("disputed, sealed asked, reads name t_alpha", proof(Some(receipt(false))), disputed(standing(Some(receipt(false)), true)), true, alpha(), disputed_over(alpha())),
        ("disputed, reads name none", proof(Some(receipt(false))), disputed(standing(Some(receipt(false)), true)), false, Vec::new(), disputed_over(Vec::new())),
        ("a failure on another platform beside a dispute, reads name t_alpha", beside_proof, beside_standing, false, alpha(), failed_beside_dispute(alpha())),
    ];
    #[allow(clippy::needless_update)]
    let narrowing = Narrowing { here: None, max_age_ms: None, now_ms: 7_200_001, ..Default::default() };
    for (name, proof, standing, sealed, names, want) in rows {
        let reads = |_: &Dispute| names.clone();
        assert_eq!(proof_report(&proof, &standing, &narrowing, sealed, &reads), want, "{name}");
    }
}
