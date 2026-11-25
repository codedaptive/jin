//! `StopCause::now`: whether a watched run must be stopped at this sample, and why.

use std::time::Duration;

use crate::hang_watch::HangWatch;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;

impl StopCause {
    /// Gives `watch` this sample (`elapsed` since the start, `output_len` the bytes in the log and the stderr log
    /// together, the tree's CPU or `None` when it could not be read) and says why the tree must be stopped now, if it
    /// must: `Hung` when the watch calls it hung, else `OverLimit` when `elapsed` is at or past `spec.limit`, else
    /// `None`. Hung is checked first, so a run that is both is reported hung.
    pub(crate) fn now(
        spec: &RunSpec,
        watch: &mut HangWatch,
        elapsed: Duration,
        output_len: u64,
        tree_cpu: Option<Duration>,
    ) -> Option<StopCause> {
        if watch.observe(elapsed, output_len, tree_cpu) {
            return Some(StopCause::Hung);
        }
        spec.limit.is_some_and(|limit| elapsed >= limit).then_some(StopCause::OverLimit)
    }
}
