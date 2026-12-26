use crate::{deadline, first_end, stop_requested_at, StopKind};
use std::time::Instant;

pub fn launch_refused() -> Option<StopKind> {
    first_end(deadline(), stop_requested_at(), Instant::now())
}
