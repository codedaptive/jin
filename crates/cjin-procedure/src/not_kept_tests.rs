use super::not_kept;
use crate::step::Step;

#[test]
fn names_the_receipt_not_kept() {
    let Step::Blocked(text) = not_kept("zut", "a", "disk full") else {
        panic!("expected a blocked step");
    };
    assert_eq!(text, "zut has no receipt in a: store not ready, results not kept: disk full");
}
