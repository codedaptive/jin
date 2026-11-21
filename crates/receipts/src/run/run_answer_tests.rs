use crate::directory::test_receipt;
use crate::receipt::Verdict;
use crate::store::Published;

use super::RunAnswer;

#[test]
fn a_ran_answer_holds_its_receipt_and_what_the_publish_did() {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let answer = RunAnswer::Ran {
        receipt: sealed.receipt.clone(),
        published: Published { shared: true, removed: vec!["0123456789abcdef".into()] },
    };
    let RunAnswer::Ran { receipt, published } = answer else {
        panic!("expected Ran");
    };
    assert_eq!(receipt, sealed.receipt);
    assert!(published.shared);
    assert_eq!(published.removed, vec!["0123456789abcdef".to_owned()]);
}

#[test]
fn ran_and_answered_by_first_differ_for_the_same_receipt() {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let ran = RunAnswer::Ran {
        receipt: sealed.receipt.clone(),
        published: Published { shared: true, removed: Vec::new() },
    };
    assert_ne!(ran, RunAnswer::AnsweredByFirst(sealed.receipt));
}

#[test]
fn answers_with_other_receipts_or_another_publish_differ() {
    let (first, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let (second, _) = test_receipt("unit", "linux-x86_64", 20, Verdict::Failed, &["t::a"]);
    assert_ne!(
        RunAnswer::AnsweredByFirst(first.receipt.clone()),
        RunAnswer::AnsweredByFirst(second.receipt)
    );
    let shared = RunAnswer::Ran {
        receipt: first.receipt.clone(),
        published: Published { shared: true, removed: Vec::new() },
    };
    let kept = RunAnswer::Ran { receipt: first.receipt, published: Published { shared: false, removed: Vec::new() } };
    assert_ne!(shared, kept);
}

#[test]
fn a_cloned_answer_equals_the_original() {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let answer = RunAnswer::Ran {
        receipt: sealed.receipt,
        published: Published { shared: true, removed: vec!["0123456789abcdef".into()] },
    };
    assert_eq!(answer.clone(), answer);
}
