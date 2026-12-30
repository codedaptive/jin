use cjin_rows::CannotWatch;

pub fn cannot_watch_fault(refusal: &CannotWatch) -> String {
    crate::ToolFault::new(
        "cannot-watch",
        "The same command once the system lets Jin watch that folder, such as with a raised watch limit",
    )
    .error(&format!("cannot watch {}: {}", refusal.folder.display(), refusal.cause))
}
