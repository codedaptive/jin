use cjin_cases::{RunnerConfig, ToolFault};

pub(super) fn init_fault_line(
    runners: &[RunnerConfig],
    source: &str,
    message: &str,
) -> (String, ToolFault) {
    let name = source.split(':').next().unwrap_or(source);
    let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
    let fault = ToolFault::from_text(message);
    let cause = if fault.is_some() {
        message.trim_end_matches(['\r', '\n']).rsplit_once('\n').map_or("", |(text, _)| text.trim_end_matches('\r'))
    } else {
        message
    };
    (
        format!("the {kind} runner's listing failed: {source}: {cause}"),
        fault.unwrap_or_else(ToolFault::internal),
    )
}
