use super::{Key, Run, State};

pub(super) fn run_by_id<'a>(state: &'a State, id: &str) -> Option<(&'a Key, &'a Run)> {
    state.runs.iter().find_map(|(key, runs)| runs.iter().find(|(obs, ..)| obs.id == id).map(|run| (key, run)))
}
