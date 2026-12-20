// codechi:test zut
use crate::unanswered::{unanswered, Unanswered};
use cjin_store::Receipt;

#[test]
fn newest_receipt_decides_whether_to_pick_every_test() {
    let partial = Receipt {
        node: "zone:a".into(), level: "zut".into(), code: "hash".into(), complete: false,
        files: Default::default(), outside: Default::default(), tests: vec![], children: vec![],
    };
    let complete = Receipt { complete: true, ..partial.clone() };
    for (receipt, expected) in [
        (None, Some(Unanswered::NoReceipt)),
        (Some(&partial), Some(Unanswered::Partial(partial.id()))),
        (Some(&complete), None),
    ] {
        assert_eq!(unanswered(receipt), expected);
    }
}
