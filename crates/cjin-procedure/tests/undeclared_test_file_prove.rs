// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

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
