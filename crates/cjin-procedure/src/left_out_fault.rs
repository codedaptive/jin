use cjin_cases::ToolFault;
use std::collections::BTreeSet;

pub(crate) fn left_out_fault(names: BTreeSet<String>) -> Option<ToolFault> {
    if names.is_empty() {
        return None;
    }
    let paths: Vec<_> = names.into_iter().collect();
    Some(ToolFault {
        reason: "left-out".into(),
        slower_path: format!("prove in a folder that holds it: {}", paths.join(", ")),
        paths,
    })
}
