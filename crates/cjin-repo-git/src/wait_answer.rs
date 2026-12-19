use cjin_runner::WaitEnd;
use std::process::ExitStatus;
use std::time::Duration;

pub(crate) fn wait_answer(
    args: &[&str],
    end: Result<WaitEnd, String>,
    limit: Duration,
    by_bound: bool,
    stopped: bool,
) -> Result<ExitStatus, String> {
    let end = if stopped { Ok(WaitEnd::Stopped) } else { end };
    let reason = match end {
        Ok(WaitEnd::Exited(status)) => return Ok(status),
        Ok(WaitEnd::Stopped) => return Err(cjin_runner::told_to_stop(&format!("git {}", args.join(" ")))),
        Ok(WaitEnd::Deadline) if by_bound => return Err(format!(
            "git {} was stopped at the bound --within gave this invocation, with every process it started; \
             it runs again on the next call.", args.join(" ")
        )),
        Ok(WaitEnd::Deadline) => format!("no answer within {} s", limit.as_secs()),
        Err(e) => e,
    };
    Err(format!(
        "git {}: {reason}; tool fault: git; slower path: the same command once git answers", args.join(" ")
    ))
}
