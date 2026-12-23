use super::eligible;

#[test]
fn build_requires_an_ignored_path_without_links() {
    for (parent, child, ignored, allowed) in [
        (false, false, true, true),
        (true, false, true, false),
        (false, true, true, false),
        (false, false, false, false),
    ] {
        assert_eq!(eligible(parent, child, ignored).is_ok(), allowed, "{parent} {child} {ignored}");
    }
}
