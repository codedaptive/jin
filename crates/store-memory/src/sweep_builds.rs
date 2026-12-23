use super::State;

pub(super) fn sweep_builds(state: &mut State, cutoff: &str) {
    state.builds.retain(|_, (_, time)| time.as_str() >= cutoff);
}
