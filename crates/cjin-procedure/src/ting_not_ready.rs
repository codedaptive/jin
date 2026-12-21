use cjin_cases::ToolFault;

pub(crate) fn ting_not_ready() -> ToolFault {
    ToolFault::new("ting-not-ready", "the same command once ready")
}
