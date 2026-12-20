use super::init_fault_line::init_fault_line;

pub(super) fn init_stop(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Option<String> {
    let (_, stopped) = refused.stopped.as_ref()?;
    let stop = refused.fatal.as_ref().filter(|fatal| fatal.starts_with("1:")).unwrap_or(stopped);
    let mut lines = Vec::new();
    for source in &refused.failed {
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            lines.push(init_fault_line(runners, source, message).0);
        }
    }
    if lines.is_empty() {
        return Some(stop.clone());
    }
    let faults = lines.join("\n");
    Some(match stop.strip_prefix("1:") {
        Some(build) => format!("1:{faults}\n{build}"),
        None => format!("{faults}\n{stop}"),
    })
}
