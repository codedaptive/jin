use super::unknown_level;
use cjin_cases::JinConfig;

#[test]
fn offers_the_configured_levels_in_order() {
    let config = JinConfig { levels: vec!["unit".into(), "integration".into()], ..JinConfig::default() };
    assert_eq!(unknown_level(&config, "other"),
        "4:other is not one of the levels in jin.toml (levels: unit, integration).\n\
         tool fault: unknown-level; slower path: a listed level (unit, integration), or the word added to levels in jin.toml");
}
