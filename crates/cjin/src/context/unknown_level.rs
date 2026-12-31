use crate::tool_fault::tool_fault;
use cjin_cases::JinConfig;

pub(crate) fn unknown_level(config: &JinConfig, level: &str) -> String {
    let listed = config.levels.join(", ");
    tool_fault(
        "unknown-level",
        &format!("a listed level ({listed}), or the word added to levels in jin.toml"),
        &format!("{level} is not one of the levels in jin.toml (levels: {listed})."),
    )
}
