use super::rank_change;
use cjin_cases::ToolFault;
use cjin_runner::{ListingError, MetFault, StopKind, Unkept};
use std::time::{Duration, Instant};

#[test]
fn ranks_change_against_listing_error() {
    let before = Instant::now();
    let since = before + Duration::from_secs(1);
    let after = since + Duration::from_secs(1);
    let fault = |met| MetFault {
        fault: ToolFault::new("lock-stale", "retry the lock"), cause: "stale lock".into(), met,
    };
    let pending = |tracer_reason: Option<&str>, faults, stop| ListingError::Pending {
        message: "listing failed".into(), tracer_reason: tracer_reason.map(str::to_owned), tests: vec!["r:carried".into()],
        stop, faults, unkept: None,
    };
    let unkept = ListingError::Pending {
        message: "file changed".into(), tracer_reason: None, tests: vec!["r:listed".into()],
        stop: None, faults: vec![], unkept: Some(Unkept::Changed("file.rs".into())),
    };
    let carried = |tracer_reason: Option<&str>, faults| ListingError::Pending {
        message: "file changed".into(), tracer_reason: tracer_reason.map(str::to_owned), tests: vec!["r:carried".into()],
        stop: None, faults, unkept: Some(Unkept::Changed("file.rs".into())),
    };
    let mark = MetFault {
        fault: ToolFault::new(cjin_cases::NO_TEMP_FOLDER, "retry"), cause: "watch mark failed".into(), met: after,
    };
    let mark_failed = |test: &str, tracer_reason: Option<&str>, faults| ListingError::Pending {
        message: "watch mark failed".into(), tracer_reason: tracer_reason.map(str::to_owned), tests: vec![test.into()],
        stop: None, unkept: None, faults,
    };
    let stop = pending(None, vec![fault(before)], Some(StopKind::Bound));
    let internal = MetFault { fault: ToolFault::internal(), cause: "Jin failed".into(), met: after };
    let earlier_internal = MetFault { fault: ToolFault::internal(), cause: "Jin failed".into(), met: before };
    let external = MetFault { fault: ToolFault::new("tool-failed", "retry"), cause: "internal".into(), met: after };
    let listing_fault = MetFault {
        fault: ToolFault::new(cjin_cases::NO_TEMP_FOLDER, "retry"), cause: "listing temp folder failed".into(), met: after,
    };
    let later_mark = MetFault {
        fault: ToolFault::new(cjin_cases::NO_TEMP_FOLDER, "retry"), cause: "watch mark failed".into(),
        met: after + Duration::from_secs(1),
    };
    let timeout = pending(None, vec![MetFault {
        fault: ToolFault::new("listing-timeout", "extend the limit"), cause: "deadline reached".into(), met: after,
    }], None);
    let rows = [
        ("stop", stop.clone(), unkept.clone(), stop),
        ("own deadline after start", timeout.clone(), unkept.clone(), timeout),
        ("tracer", pending(Some("tracer lost input"), vec![], None), unkept.clone(), carried(Some("tracer lost input"), vec![])),
        ("tracer and failed mark", pending(Some("tracer lost input"), vec![], None),
         mark_failed("r:listed", None, vec![mark.clone()]),
         mark_failed("r:carried", Some("tracer lost input"), vec![mark.clone()])),
        ("earlier internal and later failed mark", pending(None, vec![earlier_internal.clone()], None),
         mark_failed("r:listed", None, vec![mark.clone()]),
         mark_failed("r:carried", None, vec![earlier_internal, mark])),
        ("listing temp fault then change", pending(None, vec![listing_fault.clone()], None),
         unkept.clone(), carried(None, vec![listing_fault.clone()])),
        ("listing temp fault then same reason mark", pending(None, vec![listing_fault.clone()], None),
         mark_failed("r:listed", None, vec![later_mark]),
         mark_failed("r:carried", None, vec![listing_fault])),
        ("earlier fault", pending(None, vec![fault(before)], None), unkept.clone(), carried(None, vec![fault(before)])),
        ("fault at start", pending(None, vec![fault(since)], None), unkept.clone(), unkept.clone()),
        ("later fault", pending(None, vec![fault(after)], None), unkept.clone(), unkept.clone()),
        ("later internal fault", pending(None, vec![internal.clone()], None), unkept.clone(), carried(None, vec![internal])),
        ("later external fault with internal cause text", pending(None, vec![external], None), unkept.clone(), unkept.clone()),
        ("fatal", ListingError::Fatal("fatal".into()), unkept.clone(), unkept.clone()),
        ("plain pending", pending(None, vec![], None), unkept.clone(), unkept),
    ];
    let mut failed = Vec::new();
    for (label, error, second, expected) in rows {
        if std::panic::catch_unwind(|| assert_eq!(rank_change(since, error, second), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
