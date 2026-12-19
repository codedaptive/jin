use super::TestBuilds;

impl TestBuilds {
    pub fn started(&self, root: &str) -> Option<String> {
        self.slots.lock().unwrap_or_else(|e| e.into_inner()).get(root).map(|slot| slot.started.clone())
    }
}
