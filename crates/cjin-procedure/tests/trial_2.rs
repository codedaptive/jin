// codechi:test rit
//! Trial 2 (TRIAL-2.md) through the procedure, against the stand-ins: rulings 77 and 78; each fails on the k11 code.
mod stand_ins;
use stand_ins::{ran, Repo};

/// The id of a cargo unit test `name` of package `a`.
fn unit(name: &str) -> String {
    format!("rs:a/unit/a::{name}")
}

#[test]
fn r77_a_test_module_file_with_no_declaration_runs_with_its_line() {
    let mut repo = Repo::new();
    let test = unit("one_tests::works");
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/one_tests.rs".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/one_tests.rs".into(), "1".into());
    }
    repo.edit("a/one_tests.rs", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("a/one_tests.rs declares no level. Add this line")), "{}", report.text());
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert!(report.findings.iter().any(|l| l.contains("// codechi:test <level>")));
    assert!(!report.text().contains("inside product code"), "{}", report.text());
}

/// ruling 19's feedback.
#[test]
fn r77_tests_inside_product_code_still_run_with_the_feedback() {
    let mut repo = Repo::new();
    let test = unit("tests::works");
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/lib.rs".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/lib.rs".into(), "1".into());
    }
    repo.edit("a/lib.rs", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&test), "{}", report.text());
    assert!(report.findings.iter().any(|f| f.contains("a/lib.rs holds 1 tests inside product code")), "{}", report.text());
}

/// the repository level has no test: its tests are not yet known.
#[test]
fn r78_a_plan_reaching_an_undeclared_test_file_is_not_yet_known() {
    let mut repo = Repo::new();
    repo.undeclared.push("top/test_loose.py".into());
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("top/test_loose.py".into(), "1".into());
    }
    repo.reaches.insert("a/src.py".into(), vec!["a/test_one.py".into(), "top/test_loose.py".into()]);
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("rit", None, true, false);
    proved.unwrap();
    let text = report.text();
    assert!(!report.planned.iter().any(|l| l.starts_with("repo rit") && l.contains("no test")), "{text}");
    assert!(report.planned.iter().any(|l| l.starts_with("repo rit: not yet known") && l.contains("top/test_loose.py")), "{text}");
}

#[test]
fn r78_a_plan_names_a_root_whose_last_listing_failed() {
    let mut repo = Repo::new();
    repo.seen_failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (proved, result) = repo.prove("zut", Some("a"), false, false);
    assert!(stand_ins::failed(result).contains("a does not compile"), "{}", proved.text());
    let (plan, _) = repo.prove("zut", Some("a"), true, false);
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert_eq!(plan.findings.iter().filter(|f| {
        f.contains("zone:a zut: its tests cannot be known: the last listing of py:a failed") && f.contains("a does not compile")
    }).count(), 1, "{}", plan.text());
    assert_eq!(plan.exit, 0, "{}", plan.text());
    assert!(!plan.planned.iter().any(|l| l.contains("the tests in a/test_one.py")), "{}", plan.text());
    let (proven, _) = repo.proven("zut", Some("a"));
    assert_eq!(proven.exit, 1, "{}", proven.text());
    assert!(proven.refusal.is_none(), "{}", proven.text());
    assert!(proven.stop_line.as_deref().is_some_and(|s| s.contains("the last listing of py:a failed")), "{}", proven.text());
    assert!(!proven.findings.iter().any(|f| f.contains("the last listing of py:a failed")), "{}", proven.text());
}

