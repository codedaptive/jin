use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Child, ExitStatus};
use std::time::Instant;

impl CliTing {
    pub(crate) fn wait_for_call(
        &self,
        child: &mut Child,
        family: &mut cjin_runner::Family,
        args: &[&str],
        until: Option<Instant>,
    ) -> Result<ExitStatus, TingError> {
        let end = match (until, self.deadline) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let started = Instant::now();
        crate::call_end::call_end(
            family.wait(child, end),
            crate::told_to_stop::told_to_stop(args),
            self.timed_out(until, end.map_or(Default::default(), |end| end.saturating_duration_since(started))),
        )
    }
}
