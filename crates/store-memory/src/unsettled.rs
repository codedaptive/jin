use super::{newest::newest, State};
use cjin_store::{classify_outcome, test_kind, Newest, RunnerKinds, StoredOutcome};
use std::collections::BTreeSet;

pub(super) fn unsettled(state: &State, prefixes: &[String], kinds: &RunnerKinds) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut pending = BTreeSet::new();
    for prefix in prefixes {
        for ((test, _), records) in state.runs.range((prefix.clone(), String::new())..)
            .take_while(|((test, _), _)| test.starts_with(prefix.as_str()))
        {
            let kind = test_kind(kinds, test);
            for (obs, _, output, _, _) in records.iter().filter(|run| !run.1) {
                if state.unreadable.contains_key(&obs.id) {
                    found.insert(test.clone());
                    break;
                }
                let Ok(stored) = classify_outcome(kind, obs.outcome.clone(), test, || Ok::<_, std::convert::Infallible>([output]));
                if obs.outcome != "pass" && stored != StoredOutcome::Skip {
                    found.insert(test.clone());
                    break;
                }
                if !state.lost.is_empty() {
                    pending.insert(test);
                }
            }
        }
    }
    let tests: Vec<_> = pending.into_iter().filter(|test| !found.contains(*test)).cloned().collect();
    found.extend(newest(state, Some(&tests)).into_iter().filter_map(|(test, (answer, _))| {
        matches!(answer, Newest::Unusable(_)).then_some(test)
    }));
    found
}

#[cfg(test)]
#[path = "unsettled_tests.rs"]
mod tests;
