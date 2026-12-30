// codechi:test zut
use crate::{Ending, RunError, StopKind};
use cjin_rows::Reason;

#[test]
fn only_never_started_and_not_started_do_not_count_as_started() {
    for (ending, started) in [
        (Ending::Fatal("failed".into()), true),
        (Ending::Unknown { message: "unknown".into(), reason: Reason::Unclear }, true),
        (Ending::Gone { message: "gone".into() }, true),
        (Ending::FileNotFound { file: "t.py".into(), message: "missing".into() }, true),
        (Ending::LeftOut("p".into(), std::time::Instant::now()), true),
        (Ending::Learned(vec!["t".into()]), true),
        (Ending::Pending {
            message: "waiting".into(), fault: Some("busy".into()), tracer_fault: false,
            unkept: None, retry_on_change: None, reads: vec![],
        }, true),
        (Ending::Partial, true),
        (Ending::Unfinished { message: "unfinished".into() }, true),
        (Ending::Bounded { message: "cut".into(), stop: StopKind::Bound }, true),
        (Ending::NeverStarted { message: "cut".into(), stop: StopKind::Bound }, false),
        (Ending::NotStarted { message: "shut".into() }, false),
    ] {
        let error = RunError::from(ending.clone());
        assert_eq!(error.ending, ending);
        assert_eq!(error.started, started, "{ending:?}");
        assert!(error.kept.is_empty(), "{ending:?}");
        assert!(error.faults.is_empty(), "{ending:?}");
    }
}
