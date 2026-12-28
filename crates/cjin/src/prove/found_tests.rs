// codechi:test zut
use super::found::found;
use cjin_cases::ToolFault;
use cjin_repo::CommitAnswer::{Commit, Fault, NoCommit};
use cjin_runner::{MetFault, RunFault::{Failed, Stopped}, StepFault::{Run, Tool}, StopKind::Bound};
use std::time::Instant;

#[test]
fn found_maps_the_answer_to_a_commit_or_its_fault() {
    let met = Instant::now();
    let git = ToolFault::new("git", "the same command once git answers");
    for (answer, rev, given, expected) in [
        (
            Commit("0123456789abcdef0123456789abcdef01234567".into()), "main", true,
            Ok("0123456789abcdef0123456789abcdef01234567".into()),
        ),
        (
            Fault(Failed("git rev-parse --verify --quiet --end-of-options main^{commit}: fatal: bad object".into())), "main", true,
            Err(Tool(MetFault {
                fault: git.clone(), met,
                cause: "git rev-parse --verify --quiet --end-of-options main^{commit}: fatal: bad object".into(),
            })),
        ),
        (
            Fault(Failed("4:git rev-parse --verify --quiet --end-of-options main^{commit}: could not start: e; tool fault: git; slower path: the same command once git answers".into())),
            "main", false,
            Err(Tool(MetFault {
                fault: git.clone(), met,
                cause: "git rev-parse --verify --quiet --end-of-options main^{commit}: could not start: e".into(),
            })),
        ),
        (
            Fault(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into())), "HEAD", false,
            Err(Run(Stopped(Bound, "4:git was stopped at the bound --within gave this invocation".into()))),
        ),
        (
            NoCommit, "nosuchrev", true,
            Err(Run(Failed("4:--base nosuchrev names no commit.\ntool fault: usage; slower path: cjin prove --help, or the same command with a revision git resolves".into()))),
        ),
        (
            NoCommit, "HEAD", false,
            Err(Tool(MetFault {
                fault: git, met,
                cause: "git rev-parse --verify --quiet --end-of-options HEAD^{commit}: HEAD names no commit".into(),
            })),
        ),
    ] {
        assert_eq!(found(answer, rev, given, met), expected, "rev={rev}, given={given}");
    }
}
