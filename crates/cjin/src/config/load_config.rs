//! Reading `jin.toml`.

use super::JinConfig;
use std::path::Path;

/// The `jin.toml` at the top of the worktree (or the file `CJIN_CONFIG` names). Err with the cause and the fix: a missing file, a file in Jin 1's
/// form (`[[check]]`), a parse error, or a runner of a kind Jin 2.0 does not know.
pub fn load_config(top: &Path) -> Result<JinConfig, String> {
    // `CJIN_CONFIG` names another file, for a worker proving part of a repository on its own.
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| top.join("jin.toml"), std::path::PathBuf::from);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}. Write a jin.toml with a [[runner]] table for each test runner.", path.display()))?;
    config_from_text(&text, &path)
}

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
