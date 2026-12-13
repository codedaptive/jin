//! The whole `jin.toml`.

use super::{FeedbackConfig, RunnerConfig};
use serde::Deserialize;
use std::collections::BTreeMap;

/// `[[runner]]` tables, and the declarations: `outside` (files outside the worktree a test may read, hashed), `caller_env` (variables a test sees, whose
/// values are rows), `tools` (programs tests run), `platforms` (test id prefix to the platforms it runs on) and `[feedback]`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JinConfig {
    #[serde(default, rename = "runner")]
    pub runners: Vec<RunnerConfig>,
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
}
