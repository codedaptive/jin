use crate::ting_not_ready::ting_not_ready;
use crate::ting_not_ready_nothing_run::TING_NOT_READY_NOTHING_RUN;
use cjin_cases::ToolFault;

pub(crate) fn ting_fallback(text: &str) -> (ToolFault, Option<String>) {
    (ting_not_ready(), Some(format!("{TING_NOT_READY_NOTHING_RUN}: {text}")))
}
