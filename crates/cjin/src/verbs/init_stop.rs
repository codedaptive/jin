use super::init_fault_line::init_fault_line;

pub(super) fn init_stop(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Option<String> {
    let (_, stopped) = refused.stopped.as_ref()?;
    let stop = refused.fatal.as_ref().filter(|fatal| fatal.starts_with("1:")).unwrap_or(stopped);
    let mut lines = Vec::new();
    let mut first_fault = None;
    for source in &refused.failed {
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let (line, fault) = init_fault_line(runners, source, message);
            lines.push(line);
            first_fault.get_or_insert(fault);
        }
    }
    let Some(first_fault) = first_fault else { return Some(stop.clone()) };
    if let Some(build) = stop.strip_prefix("1:") {
        return Some(format!("1:{}\n{build}", lines.join("\n")));
    }
    if !cjin_runner::ended_by_stop(stop) {
        lines.push(stop.clone());
    }
    Some(first_fault.error(&lines.join("\n")))
}
