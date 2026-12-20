use super::init_fault_line::init_fault_line;
use cjin_cases::ToolFault;

pub(super) fn init_stop(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Option<String> {
    let (_, stopped) = refused.stopped.as_ref()?;
    let mut lines = Vec::new();
    let mut first_fault = None;
    let fatal = refused.fatal.as_deref();
    let build = fatal.and_then(|message| message.strip_prefix("1:"));
    if let (Some(message), None) = (fatal, build) {
        let text = message.strip_prefix("4:").unwrap_or(message);
        let fault = ToolFault::from_text(text);
        let cause = if fault.is_some() {
            text.trim_end_matches(['\r', '\n']).rsplit_once('\n')
                .map_or("", |(cause, _)| cause.trim_end_matches('\r'))
        } else {
            text
        };
        lines.push(format!("a runner's listing failed: {cause}"));
        first_fault = Some(fault.unwrap_or_else(ToolFault::internal));
    }
    for source in &refused.failed {
        if let Some((_, message)) = refused.faulted.iter().find(|(root, _)| root == source) {
            let (line, fault) = init_fault_line(runners, source, message);
            lines.push(line);
            first_fault.get_or_insert(fault);
        }
    }
    if let Some(build) = build {
        lines.push(build.to_owned());
        return Some(format!("1:{}", lines.join("\n")));
    }
    let Some(first_fault) = first_fault else { return Some(stopped.clone()) };
    if !cjin_runner::ended_by_stop(stopped) {
        lines.push(stopped.clone());
    }
    Some(first_fault.error(&lines.join("\n")))
}
