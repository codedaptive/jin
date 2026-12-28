// codechi:test zut
use super::base_commit::base_commit;
use crate::tool_fault_log::{fault_line, meet_report, meet_said, FaultsMet};
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{MetFault, RunFault::{Failed, Stopped}, StepFault, StopKind::{Bound, Ended}};
use std::{cell::Cell, time::{Duration, Instant, UNIX_EPOCH}};

#[test]
fn base_commit_resolves_a_given_base_always_and_the_default_only_outside_plan_keeping_git_faults_with_their_moment() {
    let mut planned = Report::default();
    assert_eq!(base_commit(true, false, &mut planned, || panic!("plan resolved the base")), Ok(None));
    assert_eq!((planned.faults, planned.late_faults), (vec![], vec![]));
    let met = Instant::now() + Duration::from_secs(3600);
    let fault = ToolFault::new("git", "the same command once git answers");
    let git = |cause: &str| StepFault::Tool(MetFault { fault: fault.clone(), cause: cause.into(), met });
    for (case, plan, given, resolved, expected, late) in [
        (
            "a given base under plan is resolved and not kept",
            true,
            true,
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(None),
            vec![],
        ),
        (
            "a given base that names no commit under plan is usage",
            true,
            true,
            Err(StepFault::Run(Failed("4:--base x names no commit.\ntool fault: usage; slower path: cjin prove --help, or the same command with a revision git resolves".into()))),
            Err(Failed("4:--base x names no commit.\ntool fault: usage; slower path: cjin prove --help, or the same command with a revision git resolves".into())),
            vec![],
        ),
        (
            "a given base outside plan",
            false,
            true,
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
            vec![],
        ),
        (
            "the default base outside plan",
            false,
            false,
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
            Ok(Some("0123456789abcdef0123456789abcdef01234567".into())),
            vec![],
        ),
        (
            "a git fault ends the call and is kept with the moment it was met",
            false,
            false,
            Err(git("git rev-parse --verify --end-of-options main^{commit}: exit 128")),
            Err(Failed(
                "4:git rev-parse --verify --end-of-options main^{commit}: exit 128\ntool fault: git; slower path: the same command once git answers".into(),
            )),
            vec![LateFault { fault: fault.clone(), met }],
        ),
        (
            "the bound",
            false,
            false,
            Err(StepFault::Run(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into()))),
            Err(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())),
            vec![],
        ),
        (
            "told to stop",
            false,
            false,
            Err(StepFault::Run(Stopped(Ended, "git was told to stop".into()))),
            Err(Stopped(Ended, "git was told to stop".into())),
            vec![],
        ),
    ] {
        let mut report = Report::default();
        let asked = Cell::new(false);
        let answer = base_commit(plan, given, &mut report, || {
            asked.set(true);
            resolved
        });
        assert_eq!((answer, asked.get()), (expected, true), "{case}");
        let faults: Vec<_> = late.iter().map(|late: &LateFault| late.fault.clone()).collect();
        assert_eq!((report.faults, report.late_faults), (faults, late), "{case}");
    }
}

#[test]
fn a_base_commit_git_fault_is_logged_at_the_moment_it_was_met() {
    let started = Instant::now();
    let fault = ToolFault::new("git", "the same command once git answers");
    let met = MetFault { fault, cause: "git rev-parse: exit 128".into(), met: started + Duration::from_secs(90) };
    let mut report = Report::default();
    let Err(ended) = base_commit(false, false, &mut report, || Err(StepFault::Tool(met))) else { panic!("the git fault was lost") };
    let faults = FaultsMet::new();
    meet_report(&faults, &report, Duration::from_secs(300), started);
    meet_said(&faults, ended.message(), Duration::from_secs(300));
    let lines: Vec<_> = faults.take().iter().map(|met| fault_line(met, UNIX_EPOCH + Duration::from_secs(1000), "v", "/r")).collect();
    assert_eq!(lines, [
        "{\"time\": \"1970-01-01T00:18:10Z\", \"tool\": \"ccjin\", \"version\": \"v\", \"reason\": \"git\", \"folder\": \"/r\", \"minutes_lost\": 1.5}\n",
    ]);
}
