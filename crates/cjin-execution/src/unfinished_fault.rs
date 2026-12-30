use cjin_runner::{first_reached, MetFault, StopCause};
use cjin_tracer::Traced;
use std::time::Instant;

pub(crate) fn unfinished_fault(
    run: &mut Traced, own_end: Option<Instant>, bound: Option<Instant>,
    stop_at: Option<Instant>, tool: &str, command: &str,
) -> (Option<MetFault>, bool) {
    let (Some(wait), None) = (&run.unfinished, run.code) else { return (None, false) };
    let (reached, requested) = first_reached(own_end, bound, stop_at, wait.met);
    if requested {
        run.told = true;
        return (None, false);
    }
    match reached {
        Some(StopCause::Bound) => (None, true),
        Some(_) => {
            run.over_limit = own_end;
            (None, false)
        }
        None => (Some(MetFault::new(tool, command, &wait.cause, "internal", wait.met)), false),
    }
}

#[cfg(test)]
#[path = "unfinished_fault_tests.rs"]
mod tests;
