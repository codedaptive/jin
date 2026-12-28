use cjin_cases::ToolFault;
use cjin_store::ReadOnlyRefusal;

pub fn read_only_fault(error: &str) -> Option<String> {
    match ReadOnlyRefusal::of(error) {
        Some(refusal) => Some(ToolFault::read_only_refusal(&refusal.call)),
        None => ToolFault::is_read_only_refusal(error).then(|| error.to_owned()),
    }
}
