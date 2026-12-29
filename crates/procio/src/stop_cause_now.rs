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
        told_at: Option<Duration>,
        told_due: bool,
    ) -> Option<StopCause> {
        let elapsed = read.end;
        let hung_at = watch.observe(read, output_len, tree_cpu).then(|| watch.samples[0].1 + watch.window);
        let limit_at = spec.limit.filter(|&limit| elapsed >= limit || told_at.is_some_and(|at| at >= limit));
        let (_, first) = [
            told_at.map(|at| (at, StopCause::Told)),
            limit_at.map(|at| (at, StopCause::OverLimit)),
            hung_at.map(|at| (at, StopCause::Hung)),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|&(at, _)| at)?;
        (told_due || limit_at.is_some() || hung_at.is_some()).then_some(first)
    }
}
