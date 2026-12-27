use cjin_runner::{first_end, StopKind};
use std::time::Instant;

pub(super) fn launch_stop(
    deadline: Option<Instant>,
    told: Option<Instant>,
    now: Instant,
    fits: bool,
) -> Option<StopKind> {
    first_end(deadline, told, now).or((!fits).then_some(StopKind::PassedOver))
}
