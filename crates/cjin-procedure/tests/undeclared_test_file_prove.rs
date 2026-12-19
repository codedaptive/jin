// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

#[test]
fn plan_and_run_name_the_same_undeclared_test_module() {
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
    assert!(ran(&first).contains(&test));

    repo.edit(file, "2");
    let line = "a/one_tests.rs declares no level. Add this line";
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert_eq!(plan.exit, 0, "{}", plan.text());
    assert!(plan.findings.iter().any(|f| f.contains(line)), "{}", plan.text());
    assert!(plan.planned.iter().any(|f| f.contains(file)), "{}", plan.text());
    assert!(!ran(&plan).contains(&test));
    let (run, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(run.refusal.is_none(), "{}", run.text());
    assert_eq!(run.exit, 0, "{}", run.text());
    assert!(run.findings.iter().any(|f| f.contains(line)), "{}", run.text());
    assert!(ran(&run).contains(&test));
}
