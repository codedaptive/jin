// codechi:test zut
use cjin_rows::ABSENT;

#[test]
fn empty_git_listing_keeps_only_the_root() {
    for (key, expected) in [(".", "names:e3b0c44298fc1c149afbf4c8"), ("transient", ABSENT)] {
        assert_eq!(super::stored_list_digest(key, true, Some(std::iter::empty())), expected, "{key}");
    }
}
