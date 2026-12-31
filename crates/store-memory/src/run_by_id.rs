use super::{Key, Run, State};

pub(super) fn run_by_id<'a>(state: &'a State, id: &str) -> Option<(&'a Key, &'a Run)> {
    if id.is_empty() {
        return state.runs.iter().find_map(|(key, runs)| {
            runs.iter().find(|(obs, ..)| obs.id == id).map(|run| (key, run))
        });
    }
    let (key, runs) = state.runs.get_key_value(state.run_keys.get(id)?)?;
    runs.iter().find(|(obs, ..)| obs.id == id).map(|run| (key, run))
}

#[cfg(test)]
#[path = "run_by_id_tests.rs"]
mod tests;
