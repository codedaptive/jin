// codechi:test zut
use crate::context::unresolved_tests::unresolved;

#[test]
fn show_in_does_not_need_the_worktree() {
    let temp = tempfile::tempdir().unwrap();
    for (case, result) in [("empty store", None)] {
        assert_eq!(super::show_in(unresolved(temp.path()), result), Ok(String::new()), "{case}");
    }
}
