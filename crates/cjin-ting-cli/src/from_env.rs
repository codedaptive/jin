use crate::CliTing;
use std::path::PathBuf;

impl CliTing {
    /// Uses CJIN_CCTING when set, otherwise ccting on PATH.
    pub fn from_env(top: impl Into<PathBuf>) -> Self {
        Self::new(std::env::var_os("CJIN_CCTING").unwrap_or_else(|| "ccting".into()), top)
    }
}
