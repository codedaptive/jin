use crate::attempt_state::AttemptState;
use crate::World;
use cjin_report::{Report, StopKind};

pub(crate) fn bound_stop(world: &World, state: &AttemptState, reason: &str, launched: usize, saved: bool, report: &mut Report) {
    let roots = crate::unlisted_in_scope::unlisted_in_scope(world, state).unwrap_or_else(|| {
        report.bound_left_unknown = true;
        Vec::new()
    });
    crate::stop_ending::stop_ending(StopKind::Bound, reason, &roots, launched, 0, saved, report);
}
