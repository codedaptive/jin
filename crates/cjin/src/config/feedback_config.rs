//! `[feedback]` in `jin.toml`.

use serde::Deserialize;

/// Inefficient-test feedback settings (spec section 11). `recommendations` (default true): whether feedback carries
/// Jin's recommendation; the nature of the findings is always given. `max_depth` (default 3): the depth over which a
/// test gets the code slop warning. `programs`: crate names (globs) whose tests are end-to-end by design and get no
/// deep finding. `interfaces`: crate names (globs) the repository declares as interface crates; the recommendation
/// never names one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackConfig {
    #[serde(default = "yes")]
    pub recommendations: bool,
    #[serde(default = "three")]
    pub max_depth: usize,
    #[serde(default)]
    pub programs: Vec<String>,
    #[serde(default)]
    pub interfaces: Vec<String>,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        FeedbackConfig { recommendations: true, max_depth: 3, programs: Vec::new(), interfaces: Vec::new() }
    }
}

fn yes() -> bool {
    true
}

fn three() -> usize {
    3
}
