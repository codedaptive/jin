use crate::launch_end::LaunchEnd;
use cjin_runner::first_end;
use std::time::Instant;

pub(super) fn launch_stop(
    deadline: Option<Instant>,
    told: Option<Instant>,
    now: Instant,
    fits: bool,
) -> Option<LaunchEnd> {
    first_end(deadline, told, now).map(LaunchEnd::Stopped).or((!fits).then_some(LaunchEnd::PassedOver))
}
