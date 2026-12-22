use super::State;
use cjin_store::Forgetting;

pub(super) fn forget_keys(state: &mut State, test: &str, keys: &[String], forgetting: &Forgetting) -> usize {
    let mut count = 0;
    for key in keys {
        let Some(records) = state.runs.get_mut(&(test.into(), key.clone())) else { continue };
        for r in records {
            if !r.1 && forgetting.forgets(&r.0.id, &r.0.outcome) {
                r.1 = true;
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;
