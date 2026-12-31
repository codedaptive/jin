use cjin_runner::MetFault;
use cjin_tracer::StartFault;
use std::time::Instant;

pub(crate) fn late_start(
    fault: Option<&StartFault>, deadline: Option<Instant>, tool: &str, command: &str,
) -> Option<MetFault> {
    let fault = fault.filter(|fault| deadline.is_some_and(|end| fault.met >= end))?;
    Some(MetFault::new(tool, command, &fault.cause, &fault.reason, fault.met))
}
