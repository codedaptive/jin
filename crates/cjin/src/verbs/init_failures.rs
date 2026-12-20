use super::init_fault_line::init_fault_line;

pub(super) fn init_failures(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Result<Vec<String>, String> {
    let mut first_fault = None;
    let mut lines = Vec::new();
    if let Some(fatal) = &refused.fatal {
        lines.push(format!("a runner's listing failed: {fatal}"));
    }
    for source in &refused.failed {
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let (line, fault) = init_fault_line(runners, source, message);
            if lines.is_empty() {
                first_fault = Some(fault);
            }
            lines.push(line);
        } else if refused.fatal.is_none() {
            let name = source.split(':').next().unwrap_or(source);
            let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
            let prefix = format!("{source}:");
            let why = refused.messages.iter().find(|m| m.starts_with(&prefix)).unwrap_or(source);
            lines.push(format!("the {kind} runner's listing failed: {why}"));
        }
    }
    match first_fault {
        Some(fault) => Err(fault.error(&lines.join("\n"))),
        None => Ok(lines),
    }
}
