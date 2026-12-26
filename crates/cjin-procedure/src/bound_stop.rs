use crate::attempt_state::AttemptState;
use crate::World;
use cjin_report::{Report, StopKind};

pub(crate) fn bound_stop(world: &World, state: &AttemptState, reason: &str, launched: usize, saved: bool, report: &mut Report) {
    let roots = crate::unlisted_roots::unlisted_roots(&world.config.runners, state.paths, &state.listed, &state.refused, state.call_scope.as_deref());
    state.bound_cut.set(state.bound_cut.get() || !roots.is_empty() || !report.pending.is_empty());
    crate::stop_ending::stop_ending(StopKind::Bound, reason, &roots, launched, 0, saved, report);
}
