use crate::finding_line::finding_line;
use crate::untagged::untagged;
use cjin_runner::RunFault;
use std::time::Instant;

pub(crate) fn stopped_after_refusal(
    ending: &str, refused_at: Instant, stopped_at: Option<Instant>, stop: RunFault,
) -> RunFault {
    let (kind, text) = match stop {
        RunFault::Stopped(kind, text) => (kind, text),
        other => return other,
    };
    let ending = untagged(ending);
    let text = untagged(&text);
    if !cjin_discovery::met_before_stop(refused_at, stopped_at) {
        let findings: String = ending.lines().map(finding).collect();
        return RunFault::Stopped(kind, format!("{findings}{text}"));
    }
    let repeat = cjin_report::repeat_said("");
    let mut faults: Vec<&str> = text.lines().collect();
    let stop_line = faults.pop().map(|line| line.strip_suffix(repeat.as_str()).unwrap_or(line));
    let findings: String = stop_line.into_iter().chain(faults).map(finding).collect();
    RunFault::Failed(format!("4:{findings}{ending}"))
}

fn finding(line: &str) -> String {
    finding_line(line.strip_prefix("finding: ").unwrap_or(line)) + "\n"
}

#[cfg(test)]
#[path = "stopped_after_refusal_tests.rs"]
mod tests;
