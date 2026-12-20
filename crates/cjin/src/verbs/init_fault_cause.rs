use cjin_cases::ToolFault;

pub(super) fn init_fault_cause(text: &str) -> (&str, ToolFault) {
    let Some(fault) = ToolFault::from_text(text) else {
        return (text, ToolFault::internal());
    };
    let cause = text.trim_end_matches(['\r', '\n']).rsplit_once('\n')
        .map_or("", |(cause, _)| cause.trim_end_matches('\r'));
    (cause, fault)
}
