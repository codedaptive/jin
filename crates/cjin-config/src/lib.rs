//! Checks the format and runner declarations of a configuration.
use cjin_cases::JinConfig;
use std::path::Path;
/// `jin.toml`'s text, parsed and checked; `path` names it in messages.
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
    }
    Ok(config)
}
