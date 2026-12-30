use crate::{JinConfig, RunnerConfig};

#[test]
fn runner_is_found_by_its_name() {
    let config = JinConfig {
        runners: [("unit", "cargo"), ("scripts", "pytest")]
            .map(|(name, kind)| RunnerConfig { name: name.into(), kind: kind.into(), roots: Vec::new(), program: None })
            .into(),
        ..JinConfig::default()
    };
    for (name, kind) in [("unit", Some("cargo")), ("scripts", Some("pytest")), ("cargo", None), ("", None)] {
        assert_eq!(config.runner(name).map(|runner| runner.kind.as_str()), kind, "{name:?}");
    }
}

#[test]
fn default_config_has_no_runner() {
    let config = JinConfig::default();
    assert!(config.runners.is_empty());
    assert!(config.runner("unit").is_none());
}
