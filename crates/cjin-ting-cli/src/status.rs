use crate::{parse_status::parse_status, CliTing};
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

pub const READY_BOUND: Duration = Duration::from_secs(10);

impl CliTing {
    pub(crate) fn status(&self, cap: Option<Instant>) -> Result<(), NotReady> {
        let now = Instant::now();
        let bound = cap.map_or(self.ready_bound, |end| end.saturating_duration_since(now).min(self.ready_bound));
        let until = now + bound;
        let (status, stdout, stderr) = self.call(&["status", "--json", &self.top.to_string_lossy()], None, Some(until))
            .map_err(|error| NotReady::from_error(
                error,
                Duration::from_secs(bound.as_secs() + u64::from(bound.subsec_nanos() > 0)),
            ))?;
        parse_status(status.code(), &stdout, &stderr)
    }
}
