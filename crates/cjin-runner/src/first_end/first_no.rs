use super::{first_end, GateNo};
use crate::StopKind;
use std::time::Instant;

pub fn first_no(
    store: Option<Instant>,
    deadline: Option<Instant>,
    told: Option<Instant>,
    now: Instant,
) -> Option<GateNo> {
    let end = first_end(deadline, told, now);
    let Some(at) = store else { return end.map(GateNo::End) };
    let moment = match end {
        Some(StopKind::Bound) => deadline,
        Some(StopKind::Refused) => told,
        _ => None,
    };
    if moment.is_some_and(|time| time <= at) {
        return end.map(GateNo::End);
    }
    Some(GateNo::Store)
}
