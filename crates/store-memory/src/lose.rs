use super::{Damage, Memory};

impl Memory {
    pub fn lose(&self, damage: Damage) -> Result<bool, String> {
        self.access("lose", false, |state| {
            let (test, key) = match damage {
                Damage::SetGone { test, key } | Damage::RowGone { test, key } => (test, key),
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
