//! Checks the format and runner declarations of a configuration.
mod check_levels;
mod check_zones;
use cjin_cases::JinConfig;
use std::path::Path;
/// `jin.toml`'s text, parsed and checked; `path` names it in messages. The level words are distinct single words,
/// a root is a folder alone (a test's level comes from its declaration), and each zone path belongs to one zone.
/// Roots, zone paths and `per_case` files are written as `cjin_cases::normal_path` writes them, and zone paths are
/// checked as written that way (`./a/` and `a` are one path).
pub fn config_from_text(text: &str, path: &Path) -> Result<JinConfig, String> {
    if text.lines().any(|line| line.trim() == "[[check]]") {
        return Err(format!(
            "{} is in Jin 1's form ([[check]]). Jin 2.0 reads [[runner]] tables: name, kind, roots.",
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
