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
        let hung_at = [
            watch.observe(read, output_len, tree_cpu).then(|| watch.samples[0].1 + watch.window),
            spec.quiet.filter(|&most| elapsed.saturating_sub(watch.heard) >= most).map(|most| watch.heard + most),
        ]
        .into_iter()
        .flatten()
        .min();
        if spec.limit.is_some_and(|limit| elapsed >= limit && hung_at.is_none_or(|at| limit <= at)) {
            return Some(StopCause::OverLimit);
        }
        hung_at.map(|_| StopCause::Hung)
    }
}
