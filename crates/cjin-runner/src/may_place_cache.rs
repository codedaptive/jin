use crate::{deadline, stop_requested};
use std::time::Instant;

pub fn may_place_cache() -> bool {
    !stop_requested() && deadline().is_none_or(|end| Instant::now() < end)
}
