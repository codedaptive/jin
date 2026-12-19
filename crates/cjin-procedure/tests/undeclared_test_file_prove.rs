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
fn prove_does_not_pick_a_non_test_file_as_a_new_level_declaration() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    let file = "a/helper.py";
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.texts.insert(file.into(), "# codechi:test zit\n".into());
    repo.edit(file, "2");
    repo.base.insert(file.into(), "2".into());
    repo.reaches.insert(file.into(), vec!["a/test_two.py".into()]);
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&id("a/test_two.py")), "{}", report.text());
}

#[test]
fn by_path_guess_without_a_listed_test_is_not_a_test_file() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    let file = "a/checks_case.py";
    repo.undeclared.push(file.into());
    repo.texts.insert(file.into(), "value = 1\n".into());
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.edit(file, "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(!plan.findings.iter().any(|line| line.contains("a/checks_case.py declares no level")), "{}", plan.text());
    assert!(!plan.planned.iter().any(|line| line.contains(file)), "{}", plan.text());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!report.findings.iter().any(|line| line.contains("a/checks_case.py declares no level")), "{}", report.text());
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn unplaced_target_test_does_not_make_a_sibling_a_test_file() {
    use cjin_store::Inventories;
    let mut repo = Repo::new();
    repo.swift_roots = vec!["a".into()];
    let file = "a/Tests/ShopTests/Helper.swift";
    let declared = "a/Tests/ShopTests/CartTests.swift";
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal";
    for path in [file, declared] {
        repo.states.insert(path.into(), "1".into());
        repo.base.insert(path.into(), "1".into());
    }
    repo.texts.insert(file.into(), "struct Helper {}\n".into());
    repo.declared.push((declared.into(), "zut".into()));
    repo.inline.insert(test.into(), "a/Tests/ShopTests/".into());
    repo.outcomes.insert(test.into(), "pass".into());
    repo.store.save_inventory("sw:a", "listing", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1")],
        &[test.into()], &[]).unwrap();
    repo.edit(file, "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    assert!(!plan.findings.iter().any(|line| line.contains("a/Tests/ShopTests/Helper.swift declares no level")), "{}", plan.text());
    assert!(!plan.planned.iter().any(|line| line.contains(file) && line.contains("declaring no level")), "{}", plan.text());
    assert!(!plan.planned.iter().any(|line| line.contains(file) && line.contains("new or changed test file")), "{}", plan.text());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!report.findings.iter().any(|line| line.contains("a/Tests/ShopTests/Helper.swift declares no level")), "{}", report.text());
    assert!(!report.ran.iter().any(|run| run.why.iter().any(|why| why.contains("new or changed test file"))), "{}", report.text());
}

#[test]
fn prove_reads_a_missing_listed_file_from_its_blob() {
    let mut repo = Repo::new();
    let file = "a/test_sparse.py";
    repo.undeclared.push(file.into());
    repo.outcomes.insert(id(file), "pass".into());
    repo.blobs.insert("b10b".into(), "# codechi:test zut\n".into());
    repo.edit(file, "b10b");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!report.findings.iter().any(|f| f.contains("a/test_sparse.py declares no level")), "{}", report.text());
    assert!(ran(&report).contains(&id(file)), "{}", report.text());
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
