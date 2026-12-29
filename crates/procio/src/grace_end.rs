use std::time::Instant;

use crate::StopCause;

pub(crate) fn grace_end(
    cause: Option<StopCause>,
    stop_at: Option<Instant>,
    limit_at: Option<Instant>,
    now: Instant,
    kill_due: bool,
) -> Option<Instant> {
    if !matches!(cause, None | Some(StopCause::Told)) || limit_at.is_some_and(|at| at <= now) {
        return None;
    }
    let end = stop_at.filter(|&at| at <= now)? + crate::STOP_GRACE;
    let end = limit_at.map_or(end, |limit_at| end.min(limit_at));
    (!kill_due && now < end).then_some(end)
}
