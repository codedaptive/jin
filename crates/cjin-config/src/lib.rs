//! Checks the format and runner declarations of a configuration.
mod check_levels;
mod check_zones;
use cjin_cases::JinConfig;
use std::path::Path;

/// The levels line `cjin init` writes when `jin.toml` lists none (ruling 63).
pub const LEVELS_LINE: &str = "levels = [\"zut\", \"zit\", \"rit\"]";

/// A Jin 2.0 `jin.toml` to start from.
pub const JIN2_TEMPLATE: &str = "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates\"]";

/// Err, with the line to add, when `config` lists no levels: every verb but `cjin init`, which writes the line,
/// refuses such a `jin.toml` (ruling 63).
pub fn require_levels(config: &JinConfig, path: &Path) -> Result<(), String> {
    if config.levels.is_empty() {
        return Err(format!(
            "{} lists no levels. Add this line at its top (or run cjin init, which writes it):\n{LEVELS_LINE}",
            path.display()
        ));
    }
    Ok(())
}

/// `jin.toml`'s text, parsed and checked; `path` names it in messages. The level words are distinct single words,
/// a root is a folder alone (a test's level comes from its declaration), and each zone path belongs to one zone.
/// Roots, zone paths and `per_case` files are written as `cjin_cases::normal_path` writes them, and zone paths are
/// checked as written that way (`./a/` and `a` are one path). A file in Jin 1's form is refused (`3:`) with the steps
/// that move it over (ruling 67).
pub fn config_from_text(text: &str, path: &Path) -> Result<JinConfig, String> {
    if text.lines().any(|line| line.trim() == "[[check]]") {
        return Err(format!(
            "3:{} is in Jin 1's form ([[check]] tables); Jin 2.0 reads [[runner]] tables instead. To move it over:\n\
             1. Keep the old file aside, where Jin 2.0 never reads it: git mv jin.toml jin1.toml\n\
             2. Write a new jin.toml with the level words, lowest first, and one [[runner]] per test runner: its name, its \
             kind (cargo, pytest or swift) and roots, the folders it lists tests in (a folder of Cargo packages holds every \
             package in it):\n{JIN2_TEMPLATE}\n\
             3. Run cjin init: it drafts the zones and says how to finish them.\n\
             4. Run cjin init --undeclared: it prints the declaration line each test file needs.",
            path.display()
        ));
    }
    let mut config: JinConfig = toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
    for runner in &config.runners {
        if !["pytest", "cargo", "swift"].contains(&runner.kind.as_str()) {
            return Err(format!(
                "{}: runner {} has kind {}; Jin 2.0 runs pytest, cargo and swift.",
                path.display(),
                runner.name,
                runner.kind
            ));
        }
    }
    check_levels::check_levels(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    check_zones::check_written(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    for zone in &mut config.zones {
        zone.paths = zone.paths.iter().map(|p| cjin_cases::normal_path(p)).collect();
    }
    config.feedback.per_case = config.feedback.per_case.iter().map(|p| cjin_cases::normal_path(p)).collect();
    check_zones::check_zones(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(config)
}
