use cjin_report::ToolFault;
use std::path::Path;

pub(crate) fn ting_not_ready(top: &Path, detail: &str) -> String {
    ToolFault::new("ting-not-ready", format!("ccting sync {}, then the same command", top.display()))
        .error(&format!("Ting's answer cannot be used ({detail})."))
}
