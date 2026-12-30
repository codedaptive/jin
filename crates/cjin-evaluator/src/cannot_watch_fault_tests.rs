use super::cannot_watch_fault;
use cjin_cases::ToolFault;
use cjin_rows::CannotWatch;
use std::path::PathBuf;

#[test]
fn cannot_watch_fault_names_reason_folder_and_cause() {
    let text = cannot_watch_fault(&CannotWatch {
        folder: PathBuf::from("/repo/outside"),
        cause: "watch limit reached".into(),
    });
    assert_eq!(ToolFault::from_text(&text).unwrap().reason, "cannot-watch");
    let cause = ToolFault::cause(&text).unwrap();
    assert!(cause.contains("/repo/outside"), "{cause}");
    assert!(cause.contains("watch limit reached"), "{cause}");
}
