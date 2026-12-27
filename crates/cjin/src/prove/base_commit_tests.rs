// codechi:test zut
use super::base_commit::base_commit;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{MetFault, RunFault::{Failed, Stopped}, StepFault, StopKind::{Bound, Ended}};
use std::time::{Duration, Instant};

#[test]
fn base_commit_is_none_under_plan_else_the_resolved_commit_or_the_git_fault_kept_with_its_moment() {
    let mut planned = Report::default();
    assert_eq!(base_commit(true, &mut planned, || panic!("plan resolved the base")), Ok(None));
    assert_eq!((planned.faults, planned.late_faults), (vec![], vec![]));
    let met = Instant::now() + Duration::from_secs(3600);
    let fault = ToolFault::new("git", "the same command once git answers");
    let git = |cause: &str| StepFault::Tool(MetFault { fault: fault.clone(), cause: cause.into(), met });
    for (case, resolved, expected, late) in [
        (
            "resolved",
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
            vec![],
        ),
        (
            "a git fault ends the call and is kept with the moment it was met",
            Err(git("git rev-parse --verify --end-of-options main^{commit}: exit 128")),
            Err(Failed(
                "4:git rev-parse --verify --end-of-options main^{commit}: exit 128\ntool fault: git; slower path: the same command once git answers".into(),
            )),
            vec![LateFault { fault: fault.clone(), met }],
        ),
        (
            "the bound",
            Err(StepFault::Run(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into()))),
            Err(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())),
            vec![],
        ),
        (
            "told to stop",
            Err(StepFault::Run(Stopped(Ended, "git was told to stop".into()))),
            Err(Stopped(Ended, "git was told to stop".into())),
            vec![],
        ),
    ] {
        let mut report = Report::default();
        assert_eq!(base_commit(false, &mut report, || resolved), expected, "{case}");
        let faults: Vec<_> = late.iter().map(|late: &LateFault| late.fault.clone()).collect();
        assert_eq!((report.faults, report.late_faults), (faults, late), "{case}");
    }
}
