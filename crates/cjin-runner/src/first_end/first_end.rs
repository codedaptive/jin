use crate::StopKind;
use std::time::Instant;

pub fn first_end(deadline: Option<Instant>, told: Option<Instant>, now: Instant) -> Option<StopKind> {
    if deadline.is_some_and(|end| end <= told.unwrap_or(now)) {
        return Some(StopKind::Bound);
    }
    told.map(|_| StopKind::Refused)
}
