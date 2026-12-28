// codechi:test zut
use super::git_answer;
use crate::{MetFault, StepFault, RunFault::Stopped, StopKind::{Bound, Ended}, WaitEnd};
use std::time::Duration;

const STOPPED: &str = "git rev-parse HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const BOUND: &str = "git rev-parse HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";

#[test]
fn git_answer_tells_the_bound_the_deadline_and_the_stop_apart() {
    let met = std::time::Instant::now();
    let tool = |cause: &str| StepFault::Tool(MetFault {
        fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
        cause: cause.to_owned(), met,
    });
    let rows = [
        ("deadline", Ok(WaitEnd::Deadline), false, Ended, Err(tool(
            "git rev-parse HEAD: no answer within 60 s; it was stopped with every process it started",
        ))),
        ("bound", Ok(WaitEnd::Deadline), true, Ended, Err(StepFault::Run(Stopped(Bound, BOUND.into())))),
        ("stop", Ok(WaitEnd::Stopped), false, Ended, Err(StepFault::Run(Stopped(Ended, STOPPED.into())))),
        ("bound, then a stop", Ok(WaitEnd::Stopped), true, Bound, Err(StepFault::Run(Stopped(Bound, BOUND.into())))),
        ("wait error", Err("try_wait failed".into()), false, Ended, Err(tool(
            "git rev-parse HEAD: try_wait failed",
        ))),
        #[cfg(unix)]
        ("exited", Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(256))), false, Ended, Ok(Some(1))),
    ];
    for (row, end, by_bound, kind, expected) in rows {
        let answer = git_answer(&["rev-parse", "HEAD"], met, end, Duration::from_secs(60), by_bound, kind);
        assert_eq!(answer.map(|status| status.code()), expected, "{row}");
    }
}
