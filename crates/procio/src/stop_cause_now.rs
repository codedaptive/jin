use std::ops::Range;
use std::time::Duration;

use crate::hang_watch::HangWatch;
use crate::limit_reached::limit_reached;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;

impl StopCause {
    pub(crate) fn now(
        spec: &RunSpec,
        watch: &mut HangWatch,
        read: Range<Duration>,
        output_len: u64,
        tree_cpu: Option<Duration>,
        told_at: Option<Duration>,
        told_due: bool,
    ) -> (Option<StopCause>, bool) {
        let elapsed = read.end;
        let hung_at = watch.observe(read, output_len, tree_cpu).then(|| watch.samples[0].1 + watch.window);
        let limit_at = limit_reached(spec, elapsed, told_at);
        let first = [
            told_at.map(|at| (at, StopCause::Told)),
            limit_at.map(|at| (at, StopCause::OverLimit)),
            hung_at.map(|at| (at, StopCause::Hung)),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|&(at, _)| at)
        .map(|(_, cause)| cause);
        let kill_due = told_due || limit_at.is_some() || first == Some(StopCause::Hung);
        (first, first.is_some() && kill_due)
    }
}
