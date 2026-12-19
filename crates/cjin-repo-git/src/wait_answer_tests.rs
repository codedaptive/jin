use cjin_runner::WaitEnd;
use std::time::Duration;

#[test]
fn wait_answer() {
    for (row, end, by_bound, stopped, expected) in [
        (
            "git limit",
            Ok(WaitEnd::Deadline),
            false,
            false,
            Err("git rev-list HEAD: no answer within 60 s; tool fault: git; slower path: the same command once git answers"),
        ),
        (
            "invocation bound",
            Ok(WaitEnd::Deadline),
            true,
            false,
            Err("git rev-list HEAD was stopped at the bound --within gave this invocation, with every process it started; it runs again on the next call."),
        ),
        (
            "stop requested",
            Ok(WaitEnd::Stopped),
            false,
            false,
            Err("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ),
        (
            "wait error",
            Err("try_wait failed".into()),
            false,
            false,
            Err("git rev-list HEAD: try_wait failed; tool fault: git; slower path: the same command once git answers"),
        ),
        #[cfg(unix)]
        (
            "successful exit",
            Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(0))),
            false,
            false,
            Ok(Some(0)),
        ),
        #[cfg(unix)]
        (
            "successful exit after stop",
            Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(0))),
            false,
            true,
            Err("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ),
        (
            "git limit after stop",
            Ok(WaitEnd::Deadline),
            false,
            true,
            Err("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ),
        (
            "wait error after stop",
            Err("try_wait failed".into()),
            false,
            true,
            Err("git rev-list HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ),
    ] {
        let answer = crate::wait_answer::wait_answer(&["rev-list", "HEAD"], end, Duration::from_secs(60), by_bound, stopped);
        assert_eq!(answer.map(|s| s.code()), expected.map_err(String::from), "{row}");
    }
}
