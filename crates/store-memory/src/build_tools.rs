use crate::{Key, Memory};

impl Memory {
    pub(super) fn build_tools(&self, runner: &str, tools: &[Key]) -> Vec<Key> {
        if !runner.is_empty() || !tools.is_empty() {
            return tools.to_vec();
        }
        self.7.iter().map(|build| ("cjin".to_string(), build.clone())).collect()
    }
}
