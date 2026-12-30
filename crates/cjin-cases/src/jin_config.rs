use crate::{FeedbackConfig, Limits, RunnerConfig, WatchConfig, ZoneConfig};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JinConfig {
    #[serde(default)]
    pub limits: Limits,
    #[serde(default, rename = "runner")]
    pub runners: Vec<RunnerConfig>,
    #[serde(default)]
    pub levels: Vec<String>,
    #[serde(default, rename = "zone")]
    pub zones: Vec<ZoneConfig>,
    #[serde(default)]
    pub outside: Vec<String>,
    #[serde(default)]
    pub caller_env: Vec<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub platforms: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub feedback: FeedbackConfig,
    #[serde(default)]
    pub watch: WatchConfig,
}

impl JinConfig {
    pub fn runner(&self, name: &str) -> Option<&RunnerConfig> {
        self.runners.iter().find(|r| r.name == name)
    }
}
