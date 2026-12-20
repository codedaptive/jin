use super::init_fault_cause::init_fault_cause;
use super::init_fault_line::init_fault_line;

pub(super) fn init_met(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> (Vec<String>, Option<cjin_cases::ToolFault>, Option<String>) {
    let mut lines = Vec::new();
    let mut first_fault = None;
    let fatal = refused.fatal.as_deref();
    let build = fatal.and_then(|message| message.strip_prefix("1:"));
    if let (Some(message), None) = (fatal, build) {
        let (cause, fault) = init_fault_cause(message.strip_prefix("4:").unwrap_or(message));
        lines.push(format!("a runner's listing failed: {cause}"));
        first_fault = Some(fault);
    }
    for source in &refused.failed {
        if refused.stopped.as_ref().is_some_and(|(root, _)| root == source) {
            continue;
        }
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let (line, fault) = init_fault_line(runners, source, message);
            lines.push(line);
            first_fault.get_or_insert(fault);
        } else if fatal.is_none() {
            let name = source.split(':').next().unwrap_or(source);
            let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
            let prefix = format!("{source}:");
            let why = refused.messages.iter().find(|m| m.starts_with(&prefix)).unwrap_or(source);
            lines.push(format!("the {kind} runner's listing failed: {why}"));
        }
    }
    (lines, first_fault, build.map(str::to_owned))
}
