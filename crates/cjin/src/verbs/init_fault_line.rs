use super::init_fault_cause::init_fault_cause;
use cjin_cases::{RunnerConfig, ToolFault};

pub(super) fn init_fault_line(
    runners: &[RunnerConfig],
    source: &str,
    message: &str,
) -> (String, ToolFault) {
    let name = source.split(':').next().unwrap_or(source);
    let kind = runners.iter().find(|r| r.name == name).map_or(name, |r| r.kind.as_str());
    let (cause, fault) = init_fault_cause(message);
    (format!("the {kind} runner's listing failed: {source}: {cause}"), fault)
}
