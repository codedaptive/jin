use std::path::Path;

use super::input_state_at::input_state_at;
use super::outside_state_type::OutsideState;

pub fn outside_state(check: &checks::Check, repo_root: &Path) -> Result<Vec<OutsideState>, String> {
    check
        .outside
        .iter()
        .map(|entry| {
            let state = input_state_at(entry, &repo_root.join(entry), repo_root)
                .map_err(|err| format!("could not read {entry}: {err}"))?;
            Ok(OutsideState { entry: entry.clone(), state })
        })
        .collect()
}
