use crate::{FeedbackConfig, RunnerConfig};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declared {
    #[serde(default, rename = "runner")]
    pub(crate) runners: Vec<RunnerConfig>,
    #[serde(default)]
    pub(crate) levels: Vec<String>,
    #[serde(default, rename = "zone")]
    pub(crate) zones: Vec<ZoneTable>,
    #[serde(default)]
    pub(crate) outside: Vec<String>,
    #[serde(default)]
    pub(crate) caller_env: Vec<String>,
    #[serde(default)]
    pub(crate) tools: Vec<String>,
    #[serde(default)]
    pub(crate) platforms: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub(crate) feedback: FeedbackConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ZoneTable {
    pub(crate) name: String,
    pub(crate) paths: Vec<String>,
    #[serde(default)]
    pub(crate) shared: bool,
}
