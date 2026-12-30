mod check_caller_env;
mod check_levels;
mod check_runners;
mod check_zones;
mod detected;
pub use detected::detected_runners;
mod manifest_probe;
mod runners;
mod template_for;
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

fn config_error(path: &Path, e: toml::de::Error) -> String {
    if e.message().starts_with("[limits] ") {
        return format!("{}: {}", path.display(), e.message());
    }
    format!("{}: {e}", path.display())
}

pub fn config_from_text(text: &str, path: &Path) -> Result<JinConfig, String> {
    if text.lines().any(|line| line.trim() == "[[check]]") {
        let cause = format!(
            "{} is in Jin 1's form ([[check]] tables); Jin 2.0 reads [[runner]] tables instead. To move it over:\n\
             1. Keep the old file aside, where Jin 2.0 never reads it: git mv jin.toml jin1.toml\n\
             2. Write a new jin.toml with the level words, lowest first, and one [[runner]] per test runner: its name, its \
             kind (cargo, pytest or swift) and roots, the folders it lists tests in (a folder of Cargo packages holds every \
             package in it):\n{}\n\
             3. Run cjin init: it drafts the zones and says how to finish them.\n\
             4. Run cjin init --undeclared: it prints the declaration line each test file needs.",
            path.display(), template_for(path.parent().unwrap_or(Path::new(".")))
        );
        return Err(cjin_cases::ToolFault::new(
            "old-config",
            "git mv jin.toml jin1.toml, then a jin.toml written as step 2 shows, then cjin init",
        ).error(&cause));
    }
    let mut config: JinConfig = toml::from_str(text).map_err(|e| config_error(path, e))?;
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
    check_runners::check_runners(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    check_levels::check_levels(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    check_caller_env::check_caller_env(&config.caller_env, path)?;
    check_zones::check_written(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    for zone in &mut config.zones {
        zone.paths = zone.paths.iter().map(|p| cjin_cases::normal_path(p)).collect();
    }
    config.feedback.per_case = config.feedback.per_case.iter().map(|p| cjin_cases::normal_path(p)).collect();
    check_zones::check_zones(&config).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(config)
}
