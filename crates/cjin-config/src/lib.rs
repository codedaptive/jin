//! Checks the format and runner declarations of a configuration.
mod at_level;
pub use at_level::at_level;
use cjin_cases::JinConfig;
use std::path::Path;
/// `jin.toml`'s text, parsed and checked; `path` names it in messages. A root's level must be one word.
pub fn config_from_text(text: &str, path: &Path) -> Result<JinConfig, String> {
    if text.lines().any(|line| line.trim() == "[[check]]") {
        return Err(format!(
            "{} is in Jin 1's form ([[check]]). Jin 2.0 reads [[runner]] tables: name, kind, roots.",
            path.display()
        ));
    }
    let config: JinConfig = toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
    for runner in &config.runners {
        if !["pytest", "cargo"].contains(&runner.kind.as_str()) {
            return Err(format!(
                "{}: runner {} has kind {}; Jin 2.0 runs pytest and cargo.",
                path.display(),
                runner.name,
                runner.kind
            ));
        }
        for root in &runner.roots {
            let level = root.level.as_deref().unwrap_or("word");
            if level.is_empty() || level.contains(char::is_whitespace) {
                return Err(format!("{}: root {} has level {level:?}; a level is one word.", path.display(), root.path));
            }
        }
    }
    Ok(config)
}
