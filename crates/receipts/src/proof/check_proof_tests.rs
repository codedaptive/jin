use super::{fixture_receipt, CheckProof};
use crate::key::ReceiptKey;
use crate::receipt::Verdict;

#[test]
fn check_proof_holds_its_check_key_and_receipt() {
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let proven = CheckProof {
        check: "unit".into(),
        key: key.clone(),
        receipt: Some(fixture_receipt("unit", "c0de", "linux-x86_64", 100, Verdict::Proven)),
    };
    assert_eq!(proven.check, "unit");
    assert_eq!(proven.key.code, "c0de");
    assert_eq!(proven.receipt.as_ref().map(|r| r.outcome.verdict), Some(Verdict::Proven));
    let unproven = CheckProof { receipt: None, ..proven.clone() };
    assert_eq!(proven.clone(), proven);
    assert_ne!(unproven, proven);
    assert_ne!(CheckProof { check: "lint".into(), ..proven.clone() }, proven);
}
