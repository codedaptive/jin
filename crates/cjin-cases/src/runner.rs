use crate::{JinConfig, RunnerConfig};

impl JinConfig {
    pub fn runner(&self, name: &str) -> Option<&RunnerConfig> {
        self.runners.iter().find(|r| r.name == name)
    }
}
