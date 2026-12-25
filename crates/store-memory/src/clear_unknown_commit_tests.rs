// codechi:test zut
use super::clear_unknown_commit;

#[test]
fn clear_unknown_commit_keeps_only_a_named_commit() {
    for (given, expected) in [(Some("abc"), Some("abc")), (Some(""), None), (None, None)] {
        let mut commit = given.map(str::to_owned);
        clear_unknown_commit(&mut commit);
        assert_eq!(commit.as_deref(), expected, "{given:?}");
    }
}
