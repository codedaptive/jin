use super::{fault_line, FaultLog, FaultMet};
use std::time::SystemTime;

pub(crate) fn write_faults(
    log: &dyn FaultLog,
    faults: &[FaultMet],
    call_start: SystemTime,
    version: &dyn Fn(&str) -> String,
    folder: &str,
) -> Option<String> {
    let errors: Vec<_> = faults.iter()
        .filter_map(|fault| log.append(&fault_line(fault, call_start, &version(fault.tool), folder)).err())
        .collect();
    errors.first().map(|error| format!("cjin: the tool fault log could not be written: {error}"))
}
