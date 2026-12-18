use crate::declared::Declared;
use crate::{FeedbackConfig, RunnerConfig, ZoneConfig};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "Declared")]
pub struct JinConfig {
    pub runners: Vec<RunnerConfig>,
    pub levels: Vec<String>,
    pub zones: Vec<ZoneConfig>,
    pub shared: BTreeSet<String>,
    pub outside: Vec<String>,
    pub caller_env: Vec<String>,
    pub tools: Vec<String>,
    pub platforms: BTreeMap<String, Vec<String>>,
    pub feedback: FeedbackConfig,
}

impl JinConfig {
    pub fn runner(&self, name: &str) -> Option<&RunnerConfig> {
        self.runners.iter().find(|r| r.name == name)
    }
}
