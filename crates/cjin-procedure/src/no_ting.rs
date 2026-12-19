use cjin_report::ToolFault;
use std::fmt::Display;

pub(crate) fn no_ting(error: impl Display) -> String {
    ToolFault::new("no-ting", "the command that makes Ting answer, then the same command").error(&error.to_string())
}
