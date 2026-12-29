use std::time::Duration;

use crate::limit_reached::limit_reached;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;

impl StopCause {
    pub(crate) fn unless_held(
        held: &mut Option<StopCause>,
        spec: &RunSpec,
        elapsed: Duration,
        told_at: Option<Duration>,
        told_due: bool,
        sample: impl FnOnce() -> (Option<StopCause>, bool),
    ) -> (Option<StopCause>, bool) {
        if held.is_some() {
            return (*held, told_due || limit_reached(spec, elapsed, told_at).is_some());
        }
        let (cause, kill_due) = sample();
        *held = cause.filter(|_| !kill_due);
        (cause, kill_due)
    }
}
