use crate::{parse_status::parse_status, round_up_secs::round_up_secs, status_gap::StatusGap, CliTing};
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn status_read(&self, cap: Option<Instant>) -> (Result<(), NotReady>, StatusGap, u64, Option<Vec<String>>) {
        let now = Instant::now();
        let limit = now + self.ready_bound;
        let until = cap.map_or(limit, |end| end.min(limit));
        match self.call(&["status", "--json", &self.top.to_string_lossy()], None, Some(until)) {
            Ok((status, stdout, stderr)) => {
                let (answer, gap, count, parts) = parse_status(status.code(), &stdout, &stderr, &self.top);
                (answer, gap, count, Some(parts))
            }
            Err(error) => (Err(NotReady::from_error(
                error,
                Duration::from_secs(round_up_secs(until.saturating_duration_since(now))),
            )), StatusGap::Read, u64::MAX, None),
        }
    }
}
