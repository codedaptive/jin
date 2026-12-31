// codechi:test zit
use super::environments;
use cjin_cases::{JinConfig, ToolFault};
use cjin_evaluator::Evaluator;
use cjin_rows::RowSource;

#[test]
fn the_home_value_reaches_the_outside_entries() {
    let top = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let home = home.path().canonicalize().unwrap();
    std::fs::write(home.join("x"), b"home\n").unwrap();
    let config = JinConfig { outside: vec!["~/x".into()], ..JinConfig::default() };
    let (no_home, cause) = ToolFault::no_home("~/x");
    let unresolved = no_home.error(&cause);
    for (case, given, fault, files) in [
        ("a set home resolves the ~/ entry", Some(home.as_os_str()), None, vec![home.join("x").to_string_lossy().into_owned()]),
        ("no home passes none", None, Some(unresolved), Vec::new()),
    ] {
        let evaluator = environments(&config, Evaluator::new(top.path()), given);
        assert_eq!(evaluator.outside_fault(), fault, "{case}");
        assert_eq!(evaluator.outside_files(), files, "{case}");
    }
}
