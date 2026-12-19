// codechi:test rit
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn prove_reads_the_declaration_from_the_file_not_from_ting() {
    let rows = [
        ("ting says zut, file declares nothing", "a/test_one.py", "import a\n", false,
         "a/test_one.py declares no level. Add this line"),
        ("ting says none, file declares unit", "a/test_odd.py", "# codechi:test unit\n", true,
         "a/test_odd.py declares level unit, which jin.toml does not list (levels: zut, zit, rit), so it is read as no declaration and runs at every level its place allows. Declare one of: zut, zit, rit."),
    ];
    let mut failures = Vec::new();
    for (row, file, text, ting_none, finding) in rows {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            if ting_none {
                repo.undeclared.push(file.into());
                repo.outcomes.insert(id(file), "pass".into());
                repo.base.insert(file.into(), "1".into());
            }
            repo.texts.insert(file.into(), text.into());
            repo.edit(file, "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            proved.unwrap();
            assert!(report.refusal.is_none(), "{row}: {}", report.text());
            assert_eq!(report.exit, 0, "{row}: {}", report.text());
            assert!(report.findings.iter().any(|f| f.contains(finding)), "{row}: {}", report.text());
            assert!(ran(&report).contains(&id(file)), "{row}: {}", report.text());
        });
        if result.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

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
