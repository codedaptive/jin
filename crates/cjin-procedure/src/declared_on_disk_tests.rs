// codechi:test zut
use crate::declared_level::declared_level;

#[test]
fn only_header_declarations_supply_a_level() {
    for (text, level) in [
        ("# codechi:test zut\npass", Some("zut")),
        ("\n// header\n//codechi:test rit\r\n", Some("rit")),
        ("# codechi:test custom", Some("custom")),
        ("# codechi:test zut zit", None),
        ("pass\n# codechi:test zut", None),
        ("# codechi:test", None),
    ] {
        assert_eq!(declared_level(text.as_bytes()).as_deref(), level, "{text}");
    }
}

#[test]
fn undeclared_candidates_follow_runner_roots_not_test_names() {
    let runners = [cjin_cases::RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None,
    }];
    for (file, candidate) in [("a/helper.py", true), ("b/test_b.py", false), ("a/data.json", false)] {
        assert_eq!(crate::scope::Scope::listable(&runners, file), candidate, "{file}");
    }
}
