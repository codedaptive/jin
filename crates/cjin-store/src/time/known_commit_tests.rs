// codechi:test zut
use super::known_commit;

#[test]
fn an_empty_commit_is_an_absent_one() {
    for (commit, expected) in [(None, None), (Some(""), None), (Some("abc"), Some("abc"))] {
        assert_eq!(known_commit(commit), expected, "{commit:?}");
    }
}
