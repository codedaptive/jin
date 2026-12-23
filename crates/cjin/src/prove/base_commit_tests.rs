// codechi:test zut
use super::base_commit::base_commit;

#[test]
fn base_commit_is_none_under_plan_else_the_resolved_commit_or_the_git_fault() {
    assert_eq!(base_commit(true, || panic!("plan resolved the base")), Ok(None));
    for (resolved, expected) in [
        (
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
        ),
        (
            Err("4:git rev-parse --verify --end-of-options nope^{commit}: exited with 128: fatal: Needed a single revision; tool fault: git; slower path: the same command once git answers".into()),
            Err("4:git rev-parse --verify --end-of-options nope^{commit}: exited with 128: fatal: Needed a single revision; tool fault: git; slower path: the same command once git answers\ntool fault: git; slower path: the same command once git answers".into()),
        ),
    ] {
        assert_eq!(base_commit(false, || resolved), expected);
    }
}
