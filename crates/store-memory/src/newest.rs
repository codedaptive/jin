use super::{selected, State};
use cjin_store::Newest;
use std::collections::HashMap;

pub(super) fn newest(state: &State, tests: Option<&[String]>) -> HashMap<String, (Newest, Option<i64>)> {
    let mut winners = HashMap::new();
    for (id, &(duration, time)) in selected(&state.index, tests) {
        match winners.get_mut(&id.0) {
            Some((best, _, _)) if time < *best => {}
            Some((best, winner, ms)) if time == *best => {
                if *winner != id {
                    *ms = None;
                }
                if state.lost.contains(id) {
                    *winner = id;
                }
            }
            _ => {
                winners.insert(&id.0, (time, id, Some(duration)));
            }
        }
    }
    winners.into_values().filter_map(|(_, id, duration)| {
        let answer = if state.lost.contains(id) {
            Newest::Unusable
        } else {
            duration?;
            Newest::Usable(id.1.clone())
        };
        Some((id.0.clone(), (answer, duration)))
    }).collect()
}
