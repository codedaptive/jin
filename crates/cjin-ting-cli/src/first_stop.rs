use crate::{bound_cut::bound_cut, stop_first::stop_first};
use cjin_ting::StopKind;
use std::time::Instant;

pub(crate) fn first_stop(stop: Option<Instant>, bound: Option<Instant>, own_end: Option<Instant>) -> Option<StopKind> {
    if stop.is_some() && stop_first(stop, bound, own_end) {
        return Some(StopKind::Told);
    }
    bound_cut(bound, own_end).then_some(StopKind::Bound)
}
