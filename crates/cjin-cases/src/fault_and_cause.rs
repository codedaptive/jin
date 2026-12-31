use crate::ToolFault;

pub fn fault_and_cause(text: &str) -> Option<(ToolFault, Option<String>)> {
    ToolFault::from_text(text).map(|fault| (fault, ToolFault::cause(text)))
}
