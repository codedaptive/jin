// codechi:test zut
use super::base_commit::base_commit;
use cjin_cases::ToolFault;
use cjin_runner::{MetFault, RunFault::{Failed, Stopped}, StepFault, StopKind::{Bound, Ended}};
use std::time::Instant;

#[test]
fn base_commit_is_none_under_plan_else_the_resolved_commit_or_the_git_fault() {
    assert_eq!(base_commit(true, || panic!("plan resolved the base")), Ok(None));
    let git = |cause: &str| StepFault::Tool(MetFault {
        fault: ToolFault::new("git", "the same command once git answers"),
        cause: cause.into(),
        met: Instant::now(),
    });
    for (resolved, expected) in [
        (
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
        ),
        (
            Err(git("git rev-parse --verify --end-of-options main^{commit}: exit 128")),
            Err(Failed(
                "4:git rev-parse --verify --end-of-options main^{commit}: exit 128\ntool fault: git; slower path: the same command once git answers".into(),
            )),
        ),
        (
            Err(StepFault::Run(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into()))),
            Err(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())),
        ),
        (
            Err(StepFault::Run(Stopped(Ended, "git was told to stop".into()))),
            Err(Stopped(Ended, "git was told to stop".into())),
        ),
    ] {
        assert_eq!(base_commit(false, || resolved), expected);
    }
}
