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
fn an_untracked_listing_runs_once_without_being_kept() {
    use cjin_store::Inventories;
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.untracked.push("a/test_one.py".into());
    repo.edit("a/src.py", "2");
    let (proof, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(ran(&proof), ["py:a/test_one.py::test_one"]);
    assert_eq!(proof.findings.join("\n").matches("a/test_one.py").count(), 1, "{}", proof.text());
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
}

#[test]
fn proven_without_a_listing_reports_unknown_tests_without_refusing() {
    let repo = Repo::new();
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert_eq!(report.exit, 1);
    assert!(report.refusal.is_none());
    assert_eq!(report.findings.iter().filter(|line| line.contains("py:a") && line.contains("no listing is kept for this code")).count(), 1);
    assert!(repo.listed.lock().unwrap().is_empty());
}

#[test]
fn r78_a_failed_listing_is_only_used_for_its_own_call() {
    for still_failing in [true, false] {
        let mut repo = Repo::new();
        repo.failing.push("py:a".into());
        repo.edit("a/src.py", "2");
        let (first, _) = repo.prove("zut", Some("a"), false, false);
        assert!(first.findings.iter().any(|f| f.contains("a cannot be listed")), "{}", first.text());
        if !still_failing {
            repo.failing.clear();
        }
        let (plan, result) = repo.prove("zut", Some("a"), true, false);
        result.unwrap();
        assert!(plan.refusal.is_none(), "{}", plan.text());
        assert!(!plan.text().contains("a cannot be listed"));
        assert_eq!(plan.findings.iter().filter(|line| line.contains("py:a") && line.contains("no listing is kept for this code")).count(), 1, "{}", plan.text());
        assert_eq!(plan.exit, 0, "{}", plan.text());
        let (proven, result) = repo.proven("zut", Some("a"));
        result.unwrap();
        assert_eq!(proven.exit, 1, "{}", proven.text());
        assert!(proven.refusal.is_none(), "{}", proven.text());
        assert_eq!(proven.findings.iter().filter(|f| f.contains("the tests of py:a are not known: no listing is kept for this code")).count(), 1, "{}", proven.text());
        let listings = || repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count();
        assert_eq!(listings(), 1);
        let (second, result) = repo.prove("zut", Some("a"), false, false);
        assert_eq!(listings(), 2);
        if still_failing {
            assert!(second.findings.iter().any(|f| f.contains("a cannot be listed")), "{}", second.text());
        } else {
            result.unwrap();
            assert!(second.refusal.is_none(), "{}", second.text());
            assert_eq!(ran(&second), ["py:a/test_one.py::test_one"]);
        }
    }
}

#[test]
fn failed_listing_reads_decide_what_proven_and_plan_can_report() {
    use cjin_store::Inventories;
    for tracked in [false, true] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.failed_reads.insert("py:a".into(), vec!["a/src.py".into(), "a/test_one.py".into()]);
        if !tracked {
            repo.untracked.push("a/test_one.py".into());
        }
        let (proof, result) = repo.prove("zut", Some("a"), false, false);
        assert!(result.err().unwrap().contains("a does not compile"));
        if !tracked {
            assert_eq!(proof.findings.join("\n").matches("a/test_one.py").count(), 1, "{}", proof.text());
            assert!(repo.store.inventories_of("py:a").unwrap().is_empty());
            continue;
        }
        let (proven, result) = repo.proven("zut", Some("a"));
        result.unwrap();
        let (plan, result) = repo.prove("zut", Some("a"), true, false);
        result.unwrap();
        for report in [&proven, &plan] {
            let lines: Vec<_> = report.findings.iter().filter(|line| line.contains("tests of py:a")).collect();
            assert_eq!(lines.len(), 1, "{}", report.text());
            assert!(lines[0].contains("cannot be known: its listing failed: a does not compile"), "{}", report.text());
            assert!(!lines[0].contains("no listing is kept"));
            assert!(report.refusal.is_none());
        }
        assert_eq!(plan.exit, 0);
        assert!(!plan.planned.iter().any(|l| l.contains("the tests in a/test_one.py")), "{}", plan.text());
        assert_eq!(proven.exit, 1);
        assert!(proven.findings.iter().any(|line| line.starts_with("not proven: zone:a zut") && line.contains("listing of py:a failed")));
    }
}

#[test]
fn an_older_jins_stored_failed_listing_never_answers() {
    use cjin_store::History;
    let repo = Repo::new();
    let code = cjin_repo::FileStates(repo.states.clone()).code_hash(&["a".to_string()]);
    let why = "py:a reads lab/refuse_if_training.py, which git does not track. Track it, or declare it as outside in jin.toml.";
    repo.store.save_feedback("listing", &["py:a".to_string()], &format!("py:a\t{code}\t{why}")).unwrap();
    let (plan, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    let (proven, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    for report in [&plan, &proven] {
        assert!(!report.text().contains("refuse_if_training"), "{}", report.text());
        assert!(report.refusal.is_none(), "{}", report.text());
    }
    assert!(proven.findings.iter().any(|line| line.contains("py:a") && line.contains("no listing is kept for this code")), "{}", proven.text());
}
