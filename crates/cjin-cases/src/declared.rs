use crate::{FeedbackConfig, JinConfig, RunnerConfig, ZoneConfig};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declared {
    #[serde(default, rename = "runner")]
    runners: Vec<RunnerConfig>,
    #[serde(default)]
    levels: Vec<String>,
    #[serde(default, rename = "zone")]
    zones: Vec<ZoneTable>,
    #[serde(default)]
    outside: Vec<String>,
    #[serde(default)]
    caller_env: Vec<String>,
    #[serde(default)]
    tools: Vec<String>,
    #[serde(default)]
    platforms: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    feedback: FeedbackConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ZoneTable {
    name: String,
    paths: Vec<String>,
    #[serde(default)]
    shared: bool,
}

impl From<Declared> for JinConfig {
    fn from(declared: Declared) -> Self {
        let mut shared = BTreeSet::new();
        let mut zones = Vec::with_capacity(declared.zones.len());
        for ZoneTable { name, paths, shared: is_shared } in declared.zones {
            if is_shared {
                shared.insert(name.clone());
            }
            zones.push(ZoneConfig { name, paths });
        }
        Self {
            runners: declared.runners,
            levels: declared.levels,
            zones,
            shared,
            outside: declared.outside,
            caller_env: declared.caller_env,
            tools: declared.tools,
            platforms: declared.platforms,
            feedback: declared.feedback,
        }
    }
}
