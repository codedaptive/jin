use crate::{RunError, RunFault, StopKind};

#[test]
fn only_typed_stops_leave_runs_bounded() {
    for stop in [StopKind::Refused, StopKind::Ended, StopKind::Bound] {
        let error = RunError::from(RunFault::Stopped(stop, "x".into()));
        assert_eq!(error, RunError::Bounded { message: "x".into(), stop, kept: vec![], fault: None });
    }
    let text = crate::told_to_stop("x");
    assert_eq!(RunError::from(RunFault::Failed(text.clone())), RunError::Fatal(text));
}
