use super::WatchDecision;

impl WatchDecision {
    pub fn withdraw(&self, id: &str) -> bool {
        self.told || self.lost_runs.contains(id) || self.changed.contains_key(id)
    }
}

#[cfg(test)]
#[path = "withdraw_tests.rs"]
mod tests;
