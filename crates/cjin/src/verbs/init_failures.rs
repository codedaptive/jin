use cjin_cases::ToolFault;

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
        let name = source.split(':').next().unwrap_or(source);
        let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let fault = ToolFault::from_text(message);
            let cause = if fault.is_some() {
                message.trim_end_matches(['\r', '\n']).rsplit_once('\n').map_or("", |(text, _)| text.trim_end_matches('\r'))
            } else {
                message.as_str()
            };
            if lines.is_empty() {
                first_fault = Some(fault.unwrap_or_else(ToolFault::internal));
            }
            lines.push(format!("the {kind} runner's listing failed: {source}: {cause}"));
        } else if refused.fatal.is_none() {
            let why = refused.messages.iter().find(|m| m.starts_with(source.as_str())).unwrap_or(source);
            lines.push(format!("the {kind} runner's listing failed: {why}"));
        }
    }
    match first_fault {
        Some(fault) => Err(fault.error(&lines.join("\n"))),
        None => Ok(lines),
    }
}
