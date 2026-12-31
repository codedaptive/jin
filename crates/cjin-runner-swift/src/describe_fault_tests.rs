use super::*;
use cjin_runner::StopKind;

#[test]
fn describe_fault_names_the_package_only_for_a_stop() {
    for (fault, root, expected) in [
        (RunFault::Stopped(StopKind::Ended, "told".into()), "kit",
            RunFault::Stopped(StopKind::Ended, "preparing swift package describe for kit: told".into())),
        (RunFault::Stopped(StopKind::Bound, "bound".into()), "",
            RunFault::Stopped(StopKind::Bound, "preparing swift package describe for the package at the top: bound".into())),
        (RunFault::Failed("no folder".into()), "kit", RunFault::Failed("no folder".into())),
    ] {
        assert_eq!(describe_fault(fault.into(), "swift", root), expected.into());
    }
}
