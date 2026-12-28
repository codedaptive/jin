use super::*;
use std::io;

#[test]
fn prune_fault_is_the_internal_tool_fault_naming_the_path() {
    let error = io::Error::new(
        io::ErrorKind::PermissionDenied,
        "could not remove /s/out/ModuleCache.noindex: Operation not permitted",
    );
    let before = std::time::Instant::now();
    let met = prune_fault("/s", &error);
    assert!((before..=std::time::Instant::now()).contains(&met.met));
    assert_eq!(met.cause, "/s: could not remove /s/out/ModuleCache.noindex: Operation not permitted");
    assert_eq!(met.fault.reason, "internal");
    assert_eq!(met.fault.slower_path, "the tests run by their own tool, without Jin");
}
