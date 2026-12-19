use super::default_levels;
use cjin_cases::JinConfig;
use std::path::Path;

#[test]
fn defaults_only_an_empty_list() {
    for (levels, expected) in [(vec![], vec!["zut", "zit", "rit"]), (vec!["fast".into()], vec!["fast"])] {
        let mut config = JinConfig { levels, ..JinConfig::default() };
        default_levels(&mut config, Path::new("jin.toml"));
        assert_eq!(config.levels, expected);
    }
}
