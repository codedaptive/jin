//! `[feedback]` in `jin.toml`.

use serde::Deserialize;

/// Whether inefficient-test feedback carries Jin's recommendation (default true). The nature of the findings is
/// always given; a repository with house rules of its own turns the recommendation off.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackConfig {
    #[serde(default = "yes")]
    pub recommendations: bool,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        FeedbackConfig { recommendations: true }
    }
}

fn yes() -> bool {
    true
}
