use super::*;
use cjin_runner::StopKind;

#[test]
fn listing_pending_keeps_the_message_and_the_stop_kind() {
    let met = cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::internal(), cause: "1:no scratch".into(), met: std::time::Instant::now(),
    };
    for (step, message, stop, fault) in [
        (RunFault::Failed("no scratch".into()).into(), "no scratch", None, None),
        (RunFault::Stopped(StopKind::Ended, "told".into()).into(), "told", Some(StopKind::Ended), None),
        (RunFault::Stopped(StopKind::Bound, "bound".into()).into(), "bound", Some(StopKind::Bound), None),
        (StepFault::Tool(met.clone()), "1:no scratch", None, Some(met)),
    ] {
        assert_eq!(listing_pending(step), ListingError::Pending {
            message: message.into(), stop, tracer_fault: false, changed: None, tests: vec![], fault,
        }, "{message}");
    }
}
