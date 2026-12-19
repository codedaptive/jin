use crate::run::stopped;
use crate::CliTing;
use cjin_runner::WaitEnd;
use cjin_ting::{NotYetWhy, TingError};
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
            Ok(WaitEnd::Stopped) => Err(crate::stopped_call::stopped_call(args)),
            Ok(WaitEnd::Deadline) if self.past_deadline() => Err(stopped(args)),
            Ok(WaitEnd::Deadline) => {
                let waited = end.map_or(Default::default(), |end| end.saturating_duration_since(started));
                let seconds = waited.as_secs() + u64::from(waited.subsec_nanos() > 0);
                Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent(seconds) })
            }
            Err(e) => Err(TingError::Other(e)),
        }
    }
}
