use std::ops::Range;
use std::time::Duration;

use crate::hang_watch::HangWatch;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;

impl StopCause {
    pub(crate) fn now(
        spec: &RunSpec,
        watch: &mut HangWatch,
        read: Range<Duration>,
        output_len: u64,
        tree_cpu: Option<Duration>,
        told: bool,
    ) -> Option<StopCause> {
        if told {
            return Some(StopCause::Told);
        }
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
