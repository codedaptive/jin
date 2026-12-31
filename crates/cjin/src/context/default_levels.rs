use cjin_cases::JinConfig;
use cjin_config::LEVELS_LINE;
use std::path::Path;

pub(crate) fn default_levels(config: &mut JinConfig, path: &Path) {
    if config.levels.is_empty() {
        config.levels = ["zut", "zit", "rit"].map(String::from).into();
        eprintln!("cjin: {} lists no levels; read as zut, zit and rit. Add this line at its top: {LEVELS_LINE}", path.display());
    }
}
