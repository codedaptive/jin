use super::{Damage, Memory};

impl Memory {
    pub fn lose(&self, damage: Damage) -> Result<bool, String> {
        self.access("lose", false, |state| {
            let (test, key) = match damage {
                Damage::SetGone { test, key } | Damage::RowGone { test, key } => (test, key),
                Damage::IdUnreadable { id } => {
                    let Some(key) = super::run_by_id::run_by_id(state, &id).map(|(key, _)| key.clone()) else {
                        return Ok(false);
                    };
                    let Some((obs, ..)) = state.runs.get_mut(&key)
                        .and_then(|runs| runs.iter_mut().find(|(obs, ..)| obs.id == id)) else {
                        return Ok(false);
                    };
                    state.unreadable.remove(&id);
                    state.run_keys.remove(&id);
                    obs.id.clear();
                    state.unreadable.insert(obs.id.clone(), "its id cannot be read".into());
                    return Ok(true);
                }
                Damage::Unreadable { id, reason } => {
                    if super::run_by_id::run_by_id(state, &id).is_none() {
                        return Ok(false);
                    }
                    state.unreadable.insert(id, reason);
                    return Ok(true);
                }
            };
            let key = (test, key);
            if state.index.contains_key(&key) {
                state.lost.insert(key);
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }
}

#[cfg(test)]
#[path = "lose_tests.rs"]
mod tests;
