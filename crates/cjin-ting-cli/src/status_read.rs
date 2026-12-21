use crate::{parse_status::parse_status, status_gap::StatusGap, CliTing};
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn status_read(&self, cap: Option<Instant>) -> (Result<(), NotReady>, StatusGap) {
        let now = Instant::now();
        let bound = cap.map_or(self.ready_bound, |end| end.saturating_duration_since(now).min(self.ready_bound));
        let until = now + bound;
        match self.call(&["status", "--json", &self.top.to_string_lossy()], None, Some(until)) {
            Ok((status, stdout, stderr)) => parse_status(status.code(), &stdout, &stderr),
            Err(error) => (Err(NotReady::from_error(
                error,
                Duration::from_secs(bound.as_secs() + u64::from(bound.subsec_nanos() > 0)),
            )), StatusGap::Read),
        }
    }
}
