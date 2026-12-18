// codechi:test zut
mod stand_ins;
use cjin_procedure::{undeclared_test_file, Known::*};
use stand_ins::{ran, Repo};
use std::collections::BTreeMap;

#[test]
fn declarations_and_listings_take_priority_over_names() {
    let declared = BTreeMap::from([("a/one_tests.rs".to_string(), "zut")]);
    let empty = BTreeMap::new();
    for (row, file, levels, listed, expected) in [
        ("declared", "a/one_tests.rs", &declared, Some(Refused), false),
        ("module name", "a/one_tests.rs", &empty, None, true),
        ("listed test", "a/test_loose.py", &empty, Some(Refused), true),
        ("product test", "a/src.rs", &empty, Some(Product), false),
        ("source name", "a/src.rs", &empty, None, false),
        ("empty module", "a/one_tests.rs", &empty, Some(NoTest), false),
    ] {
        assert_eq!(undeclared_test_file(file, levels, listed), expected, "{row}");
    }
}

#[test]
fn plan_and_run_refuse_the_same_undeclared_test_module() {
    let mut repo = Repo::new();
    let file = "a/one_tests.rs";
    let test = "rs:a/unit/a::one_tests::works".to_string();
    repo.inline.insert(test.clone(), file.into());
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.undeclared.push(file.into());
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(!ran(&first).contains(&test));

    repo.edit(file, "2");
    let refusal = "a/one_tests.rs declares no level. Add this line";
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(plan.refusal.as_deref().unwrap_or_default().contains(refusal), "{}", plan.text());
    assert!(!ran(&plan).contains(&test));
    let (run, proved) = repo.prove("zut", Some("a"), false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.contains(refusal), "{error} {}", run.text());
    assert!(!ran(&run).contains(&test));
}
