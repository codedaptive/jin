use crate::StopKind;
use std::time::Instant;

pub fn run_end_kind(by_bound: bool, deadline: Option<Instant>, told: Option<Instant>) -> Option<StopKind> {
    let Some(told) = told else { return by_bound.then_some(StopKind::Bound) };
    if by_bound && deadline.is_some_and(|end| end <= told) {
        return Some(StopKind::Bound);
    }
    Some(StopKind::Ended)
}
