use super::*;
use std::io;

#[test]
fn prune_fault_is_the_internal_tool_fault_naming_the_path() {
    let error = io::Error::new(
        io::ErrorKind::PermissionDenied,
        "could not remove /s/out/ModuleCache.noindex: Operation not permitted",
    );
    let text = prune_fault("/s", &error);
    assert_eq!(
        text,
        "4:/s: could not remove /s/out/ModuleCache.noindex: Operation not permitted\ntool fault: internal; slower path: the tests run by their own tool, without Jin"
    );
    assert!(cjin_cases::ToolFault::from_text(&text).is_some_and(|fault| fault.reason == "internal"));
}
