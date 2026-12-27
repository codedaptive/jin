// codechi:test zut
use super::git_answer;
use crate::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended}, WaitEnd};
use std::time::Duration;

const STOPPED: &str = "git rev-parse HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const BOUND: &str = "git rev-parse HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";

#[test]
fn git_answer_tells_the_bound_the_deadline_and_the_stop_apart() {
    let rows = [
        ("deadline", Ok(WaitEnd::Deadline), false, Ended, Err(Failed(
            "4:git rev-parse HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers".into(),
        ))),
        ("bound", Ok(WaitEnd::Deadline), true, Ended, Err(Stopped(Bound, BOUND.into()))),
        ("stop", Ok(WaitEnd::Stopped), false, Ended, Err(Stopped(Ended, STOPPED.into()))),
        ("bound, then a stop", Ok(WaitEnd::Stopped), true, Bound, Err(Stopped(Bound, BOUND.into()))),
        ("wait error", Err("try_wait failed".into()), false, Ended, Err(Failed(
            "4:git rev-parse HEAD: try_wait failed; tool fault: git; slower path: the same command once git answers".into(),
        ))),
        #[cfg(unix)]
        ("exited", Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(256))), false, Ended, Ok(Some(1))),
    ];
    for (row, end, by_bound, kind, expected) in rows {
        let answer = git_answer(&["rev-parse", "HEAD"], end, Duration::from_secs(60), by_bound, kind);
        assert_eq!(answer.map(|status| status.code()), expected, "{row}");
    }
}
