use cjin_rows::CannotWatch;

#[cfg(test)]
#[path = "cannot_watch_fault_tests.rs"]
mod cannot_watch_fault_tests;

pub fn cannot_watch_fault(refusal: &CannotWatch) -> String {
    cjin_cases::ToolFault::new(
        "cannot-watch",
        "The same command once the system lets Jin watch that folder, such as with a raised watch limit",
    )
    .error(&format!("cannot watch {}: {}", refusal.folder.display(), refusal.cause))
}
