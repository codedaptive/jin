use super::CoverRules;

#[test]
fn the_default_rules_ignore_nothing_and_add_nothing() {
    let rules = CoverRules::default();
    assert!(rules.ignore.is_empty());
    assert!(rules.also.is_empty());
}

#[test]
fn rules_hold_their_ignore_and_also_lists() {
    let rules = CoverRules { ignore: vec!["Cargo.lock".into()], also: vec!["fixtures".into()] };
    assert_eq!(rules.ignore, vec!["Cargo.lock".to_string()]);
    assert_eq!(rules.also, vec!["fixtures".to_string()]);
}

#[test]
fn a_clone_is_independent_of_the_original() {
    let original = CoverRules { ignore: vec!["Cargo.lock".into()], also: Vec::new() };
    let mut copy = original.clone();
    copy.also.push("fixtures".into());
    assert!(original.also.is_empty());
    assert_eq!(copy.ignore, vec!["Cargo.lock".to_string()]);
    assert_eq!(copy.also, vec!["fixtures".to_string()]);
}
