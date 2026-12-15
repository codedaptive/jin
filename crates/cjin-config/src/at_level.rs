//! Keep the test roots a level covers.
use cjin_cases::JinConfig;

/// `config` with only the test roots whose level is `level` or a level listed before it in `levels`; a runner left
/// with no root is dropped. Err when `level` is not one of `levels`, when a root has no level (naming each such root
/// and the line to write), or when no root has a level `level` covers.
pub fn at_level(config: &JinConfig, level: &str) -> Result<JinConfig, String> {
    let Some(top) = config.levels.iter().position(|word| word == level) else {
        let listed = if config.levels.is_empty() { "none".to_string() } else { config.levels.join(", ") };
        return Err(format!("{level} is not one of the levels in jin.toml (levels: {listed})."));
    };
    let covered = &config.levels[..=top];
    let missing: Vec<String> = config
        .runners
        .iter()
        .flat_map(|runner| runner.roots.iter().filter(|root| root.level.is_none()).map(move |root| (runner, root)))
        .map(|(runner, root)| {
            format!("{}:{} has no level. In jin.toml write it as {{ path = {:?}, level = \"<word>\" }}.", runner.name, root.path, root.path)
        })
        .collect();
    if !missing.is_empty() {
        return Err(missing.join("\n"));
    }
    let mut kept = config.clone();
    for runner in &mut kept.runners {
        runner.roots.retain(|root| root.level.as_ref().is_some_and(|word| covered.contains(word)));
    }
    kept.runners.retain(|runner| !runner.roots.is_empty());
    if kept.runners.is_empty() {
        return Err(format!("No test root in jin.toml has level {level} or a level below it."));
    }
    Ok(kept)
}
