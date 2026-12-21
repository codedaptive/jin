use crate::{parse_status::parse_status, CliTing};
use cjin_ting::NotReady;
use std::time::{Duration, Instant};

pub const READY_BOUND: Duration = Duration::from_secs(10);

impl CliTing {
    pub(crate) fn status(&self, cap: Option<Instant>) -> Result<(), NotReady> {
        let until = Instant::now() + self.ready_bound;
        let until = cap.map_or(until, |end| end.min(until));
        let (status, stdout, stderr) = self.call(&["status", "--json", &self.top.to_string_lossy()], None, Some(until))
            .map_err(|error| NotReady::from_error(error, self.ready_bound))?;
        parse_status(status.code(), &stdout, &stderr)
    }
}
