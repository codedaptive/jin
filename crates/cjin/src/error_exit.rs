use crate::fault_line::fault_line;
use crate::internal_path::INTERNAL_PATH;
use cjin_runner::RunFault;

pub(crate) fn error_exit(error: &RunFault, allow_finding: bool, outranked: bool, kept: Option<bool>) -> (i32, String) {
    let text = error.message();
    let (tag, detail) = text.split_once(':')
        .filter(|(tag, _)| !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(("", text));
    let faulted = detail.lines().any(fault_line);
    let unsaved = crate::save_failed::save_failed(kept);
    if matches!(error, RunFault::Stopped(..)) && !faulted && !unsaved {
        return (if outranked { 4 } else { 5 }, detail.to_owned());
    }
    if tag == "1" && allow_finding {
        return (1, detail.to_owned());
    }
    let message = if faulted {
        detail.to_owned()
    } else if unsaved {
        format!("{detail}\n{}", cjin_cases::ToolFault::store_not_ready().line())
    } else {
        format!("{detail}\ntool fault: internal; slower path: {INTERNAL_PATH}")
    };
    (4, message)
}
