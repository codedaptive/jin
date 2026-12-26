// codechi:test zut
use super::base_commit::base_commit;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::Bound};

#[test]
fn base_commit_is_none_under_plan_else_the_resolved_commit_or_the_git_fault() {
    assert_eq!(base_commit(true, || panic!("plan resolved the base")), Ok(None));
    for (resolved, expected) in [
        (
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
        ),
        (
            Err(Failed("git merge-base: boom".into())),
            Err(Failed("4:git merge-base: boom\ntool fault: git; slower path: the same command once git answers".into())),
        ),
        (
            Err(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())),
            Err(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())),
        ),
        (
            Err(Failed("4:git failed\ntool fault: git; slower path: retry".into())),
            Err(Failed("4:git failed\ntool fault: git; slower path: retry".into())),
        ),
        (
            Err(Stopped(Bound, "Ting was stopped at the call's --within bound; the same command asks again".into())),
            Err(Stopped(Bound, "Ting was stopped at the call's --within bound; the same command asks again".into())),
        ),
    ] {
        assert_eq!(base_commit(false, || resolved), expected);
    }
}
