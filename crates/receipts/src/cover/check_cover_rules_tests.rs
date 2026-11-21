use checks::{read_checks, Check, CheckFile};

use super::check_cover_rules;

fn check(text: &str) -> Check {
    let read = read_checks(&[CheckFile { path: "tensile.toml".into(), text: text.into() }], &|_| true);
    assert_eq!(read.problems, Vec::new());
    read.checks.into_iter().next().unwrap()
}

#[test]
fn the_rules_are_the_checks_ignore_and_also() {
    let rules = check_cover_rules(&check(
        "[[check]]\nid = \"a\"\nrun = \"cargo test\"\nignore = [\"Cargo.lock\", \"*.gen\"]\nalso = [\"fixtures/\"]\n",
    ));
    assert_eq!(rules.ignore, vec!["Cargo.lock".to_string(), "*.gen".to_string()]);
    assert_eq!(rules.also, vec!["fixtures".to_string()]);
}

#[test]
fn a_check_that_declares_neither_has_empty_rules() {
    let rules = check_cover_rules(&check("[[check]]\nid = \"a\"\nrun = \"cargo test\"\n"));
    assert!(rules.ignore.is_empty());
    assert!(rules.also.is_empty());
}
