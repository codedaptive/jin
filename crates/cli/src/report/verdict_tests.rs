use super::Verdict;
use receipts::Verdict as R;

#[test]
fn the_default_is_unproven() {
    assert_eq!(Verdict::default(), Verdict::Unproven);
}

#[test]
fn the_default_is_not_proven() {
    assert_ne!(Verdict::default(), Verdict::Receipt(R::Proven));
}
