use crate::attempt_state::AttemptState;
use crate::World;

pub(crate) fn unlisted_in_scope(world: &World, state: &AttemptState) -> Option<Vec<String>> {
    let scope = state.call_scope.as_ref()?;
    Some(crate::unlisted_roots::unlisted_roots(
        &world.config.runners, state.paths, &state.listed, &state.refused, scope.as_deref(),
    ))
}
