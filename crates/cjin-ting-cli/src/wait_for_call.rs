use crate::CliTing;
use cjin_runner::WaitEnd;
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
        match family.wait(child, end) {
            Ok(WaitEnd::Exited(status)) => Ok(status),
            Ok(WaitEnd::Stopped) => Err(crate::told_to_stop::told_to_stop(args)),
            Ok(WaitEnd::Deadline) => {
                Err(self.timed_out(until, end.map_or(Default::default(), |end| end.saturating_duration_since(started))))
            }
            Err(e) => Err(TingError::Other(e)),
        }
    }
}
