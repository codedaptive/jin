use crate::receipt::Verdict;

use super::{answer_for_check, CheckRules};
use super::{fixture_key, fixture_stored};

#[test]
fn an_answer_holds_the_whole_receipt_not_only_its_id() {
    let mut candidate = fixture_stored("a1", "linux-x86_64", 10, Verdict::Failed);
    candidate.receipt.outcome.reason = "1 test failed".into();
    candidate.receipt.machine = "build-box".into();
    let answer = answer_for_check(&[candidate], &fixture_key(), &CheckRules::default()).unwrap();
    assert_eq!(answer.receipt.outcome.reason, "1 test failed");
    assert_eq!(answer.receipt.machine, "build-box");
    assert_eq!(answer.receipt.outcome.verdict, Verdict::Failed);
}
