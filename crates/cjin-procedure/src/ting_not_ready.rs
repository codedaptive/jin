use cjin_cases::ToolFault;

pub(crate) fn ting_not_ready() -> ToolFault {
    ToolFault::new("ting-not-ready", "The same command once Ting is ready")
}
