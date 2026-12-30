mod check_caller_env;
mod check_levels;
mod check_runners;
mod check_zones;
mod config_from_table;
pub use config_from_table::config_from_table;
mod place_read;
pub use place_read::PlaceRead;
mod settings_file;
pub use settings_file::SettingsFile;
mod settings_from_named;
pub use settings_from_named::settings_from_named;
mod settings_from_places;
pub use settings_from_places::settings_from_places;
mod detected;
pub use detected::detected_runners;
mod manifest_probe;
mod runners;
mod template_for;
#[cfg(test)]
mod config_from_table_tests;
#[cfg(test)]
mod place_read_tests;
#[cfg(test)]
mod settings_file_tests;
#[cfg(test)]
mod settings_from_named_tests;
#[cfg(test)]
mod settings_from_places_tests;
#[cfg(test)]
mod watch_key_tests;
pub use template_for::template_for;
use cjin_cases::JinConfig;
use std::path::Path;

/// The levels line `cjin init` writes when `jin.toml` lists none (ruling 63).
pub const LEVELS_LINE: &str = "levels = [\"zut\", \"zit\", \"rit\"]";

pub fn require_levels(config: &JinConfig, path: &Path) -> Result<(), String> {
    if config.levels.is_empty() {
        return Err(format!(
            "{} lists no levels. Add this line at its top (or run cjin init, which writes it):\n{LEVELS_LINE}",
            path.display()
        ));
    }
    Ok(())
}
