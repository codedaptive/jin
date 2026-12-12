use super::may_be_parent::may_be_parent;

#[test]
fn rejects_only_a_parent_started_after_its_child() {
    for (parent, child, expected) in [
        (Some(2), Some(1), false),
        (Some(1), Some(2), true),
        (Some(1), Some(1), true),
        (None, Some(1), true),
        (Some(1), None, true),
        (None, None, true),
    ] {
        assert_eq!(may_be_parent(parent, child), expected, "parent {parent:?}, child {child:?}");
    }
}
