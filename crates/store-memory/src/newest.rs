use super::{selected, State};
use cjin_store::Newest;
use std::collections::HashMap;

pub(super) fn newest(state: &State, tests: Option<&[String]>) -> HashMap<String, (Newest, i64)> {
    let mut winners = HashMap::new();
    for (id, &(duration, _)) in selected(&state.index, tests) {
        let Some(time) = super::key_time(state, id) else { continue };
        match winners.get(&id.0) {
            Some((best, _, _)) if time < *best => {}
            _ => {
                winners.insert(&id.0, (time, id, duration));
            }
        }
    }
    winners.into_values().map(|(_, id, duration)| {
        let answer = if state.lost.contains(id) {
            Newest::Unusable(id.1.clone())
        } else {
            Newest::Usable(id.1.clone())
        };
        (id.0.clone(), (answer, duration))
    }).collect()
}
