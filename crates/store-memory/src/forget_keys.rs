use super::State;

pub(super) fn forget_keys(state: &mut State, test: &str, keys: &[String]) -> usize {
    let mut count = 0;
    for key in keys {
        if let Some(records) = state.runs.get_mut(&(test.into(), key.clone())) {
            for r in records {
                r.1 = true;
                count += 1;
            }
        }
    }
    count
}
