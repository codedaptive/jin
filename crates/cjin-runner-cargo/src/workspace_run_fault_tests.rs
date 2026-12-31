use super::workspace_run_fault::workspace_run_fault;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};
use std::path::Path;

#[test]
fn only_a_failure_is_read_for_a_workspace_fault() {
    let refusal = "error: current package believes it's in a workspace when it's not: x";
    let rows = [
        (Failed(refusal.into()), Failed(format!("1:Cargo refuses to list a package its workspace does not list: {refusal}"))),
        (Failed("error: broken".into()), Failed("error: broken".into())),
        (Stopped(Refused, refusal.into()), Stopped(Refused, refusal.into())),
        (Stopped(Ended, refusal.into()), Stopped(Ended, refusal.into())),
        (Stopped(Bound, refusal.into()), Stopped(Bound, refusal.into())),
    ];
    for (fault, expected) in rows {
        assert_eq!(workspace_run_fault(Path::new("/w"), false, fault.clone().into(), std::time::Instant::now()), expected.into(), "{fault:?}");
    }
}
