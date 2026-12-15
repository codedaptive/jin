//! Keep only the test roots of one level.
use cjin_cases::JinConfig;

/// `config` with only the test roots whose level is `level`; a runner left with no root is dropped. Err when a root
/// has no level, since Jin cannot tell whether its tests are at `level` (naming each such root and the line to
/// write), or when no root has `level`.
pub fn at_level(config: &JinConfig, level: &str) -> Result<JinConfig, String> {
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
        runner.roots.retain(|root| root.level.as_deref() == Some(level));
    }
    kept.runners.retain(|runner| !runner.roots.is_empty());
    if kept.runners.is_empty() {
        return Err(format!("No test root in jin.toml has level {level}."));
    }
    Ok(kept)
}
