use super::{fault_tool, log_fault};

pub(crate) fn log_report(reasons: impl IntoIterator<Item = String>, wide: bool) {
    for reason in reasons {
        log_fault(fault_tool(&reason), &reason);
    }
    if wide {
        log_fault("ccting", "ting-not-ready");
    }
}
