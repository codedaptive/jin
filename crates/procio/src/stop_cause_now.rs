//! `StopCause::now`: whether a watched run must be stopped at this sample, and why.

use std::ops::Range;
use std::time::Duration;

use crate::hang_watch::HangWatch;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;

impl StopCause {
    /// Gives `watch` this sample (`read` the span since the start within which the CPU was read, `output_len` the
    /// bytes in the log and the stderr log together, the tree's CPU or `None` when it could not be read) and says why
    /// the tree must be stopped now, if it must: `Hung` when the watch calls it hung or the output has not grown for
    /// `spec.quiet`, else `OverLimit` when
    /// `read.end` is at or past `spec.limit`, else `None`. Hung is checked first, so a run that is both is reported
    /// hung.
    pub(crate) fn now(
        spec: &RunSpec,
        watch: &mut HangWatch,
        read: Range<Duration>,
        output_len: u64,
        tree_cpu: Option<Duration>,
    ) -> Option<StopCause> {
        let elapsed = read.end;
        if watch.output_len != Some(output_len) {
            watch.heard = elapsed;
        }
        let quiet = spec.quiet.is_some_and(|most| elapsed.saturating_sub(watch.heard) >= most);
        if watch.observe(read, output_len, tree_cpu) || quiet {
            return Some(StopCause::Hung);
        }
        spec.limit.is_some_and(|limit| elapsed >= limit).then_some(StopCause::OverLimit)
    }
}
