// codechi:test zut
use super::git_answer;
use crate::WaitEnd;
use std::time::Duration;

const STOPPED: &str = "git rev-parse HEAD was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

#[test]
fn git_answer_tells_the_bound_the_deadline_and_the_stop_apart() {
    let rows: Vec<(&str, Result<WaitEnd, String>, bool, bool, Result<Option<i32>, &str>)> = vec![
        ("deadline", Ok(WaitEnd::Deadline), false, false, Err(
            "4:git rev-parse HEAD: no answer within 60 s; it was stopped with every process it started; tool fault: git; slower path: the same command once git answers",
        )),
        ("bound", Ok(WaitEnd::Deadline), true, false, Err(
            "git rev-parse HEAD was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.",
        )),
        ("stop", Ok(WaitEnd::Stopped), false, false, Err(STOPPED)),
        ("wait error", Err("try_wait failed".into()), false, false, Err(
            "4:git rev-parse HEAD: try_wait failed; tool fault: git; slower path: the same command once git answers",
        )),
        ("deadline after stop", Ok(WaitEnd::Deadline), false, true, Err(STOPPED)),
        #[cfg(unix)]
        ("exited", Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(256))), false, false, Ok(Some(1))),
        #[cfg(unix)]
        ("exited after stop", Ok(WaitEnd::Exited(std::os::unix::process::ExitStatusExt::from_raw(0))), false, true, Err(STOPPED)),
    ];
    for (row, end, by_bound, stopped, expected) in rows {
        let answer = git_answer(&["rev-parse", "HEAD"], end, Duration::from_secs(60), by_bound, stopped);
        assert_eq!(answer.as_ref().map(|status| status.code()).map_err(String::as_str), expected, "{row}");
    }
}
