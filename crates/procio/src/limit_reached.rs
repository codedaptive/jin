use std::time::Duration;

use crate::run_spec::RunSpec;

pub(crate) fn limit_reached(spec: &RunSpec, elapsed: Duration, told_at: Option<Duration>) -> Option<Duration> {
    spec.limit.filter(|&limit| elapsed >= limit || told_at.is_some_and(|at| at >= limit))
}
