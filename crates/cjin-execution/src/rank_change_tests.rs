use super::rank_change;
use cjin_cases::ToolFault;
use cjin_runner::{ListingError, MetFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn ranks_change_against_listing_error() {
    let before = Instant::now();
    let since = before + Duration::from_secs(1);
    let after = since + Duration::from_secs(1);
    let fault = |met| MetFault {
        fault: ToolFault::new("lock-stale", "retry the lock"), cause: "stale lock".into(), met,
    };
    let pending = |tracer_fault, fault, stop| ListingError::Pending {
        message: "listing failed".into(), tracer_fault, tests: vec!["r:carried".into()],
        stop, fault, changed: None,
    };
    let unkept = ListingError::Pending {
        message: "file changed".into(), tracer_fault: false, tests: vec!["r:listed".into()],
        stop: None, fault: None, changed: Some("file.rs".into()),
    };
    let carried = |tracer_fault, fault| ListingError::Pending {
        message: "file changed\nlisting failed".into(), tracer_fault, tests: vec!["r:carried".into()],
        stop: None, fault, changed: Some("file.rs".into()),
    };
    let stop = pending(false, Some(fault(before)), Some(StopKind::Bound));
    let internal = MetFault { fault: ToolFault::internal(), cause: "Jin failed".into(), met: after };
    let external = MetFault { fault: ToolFault::new("tool-failed", "retry"), cause: "internal".into(), met: after };
    let rows = [
        ("stop", stop.clone(), stop),
        ("tracer", pending(true, None, None), carried(true, None)),
        ("earlier fault", pending(false, Some(fault(before)), None), carried(false, Some(fault(before)))),
        ("fault at start", pending(false, Some(fault(since)), None), unkept.clone()),
        ("later fault", pending(false, Some(fault(after)), None), unkept.clone()),
        ("later internal fault", pending(false, Some(internal.clone()), None), carried(false, Some(internal))),
        ("later external fault with internal cause text", pending(false, Some(external), None), unkept.clone()),
        ("fatal", ListingError::Fatal("fatal".into()), unkept.clone()),
        ("plain pending", pending(false, None, None), unkept.clone()),
    ];
    let mut failed = Vec::new();
    for (label, error, expected) in rows {
        if std::panic::catch_unwind(|| assert_eq!(rank_change(since, error, unkept.clone()), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
