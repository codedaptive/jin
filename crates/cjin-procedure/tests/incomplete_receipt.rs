// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

fn repo_with_receipt(full: bool, undeclared: bool) -> Repo {
    let mut repo = Repo::new();
    repo.head = Some("x0".into());
    repo.states.insert("a/test_new.py".into(), "1".into());
    repo.base.insert("a/test_new.py".into(), "1".into());
    if undeclared {
        repo.undeclared.push("a/test_new.py".into());
    } else {
        repo.declared.push(("a/test_new.py".into(), "zut".into()));
    }
    repo.outcomes.insert(id("a/test_new.py"), "pass".into());
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, full);
    proved.unwrap_or_else(|e| panic!("{e}: {}", first.text()));
    assert_eq!(first.exit, 0, "{}", first.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert_eq!(receipt.complete, full, "{}", first.text());
    assert!(receipt.tests.iter().any(|t| t.test == id("a/test_one.py")));
    if !full {
        assert!(!receipt.tests.iter().any(|t| t.test == id("a/test_new.py") || t.test == id("a/test_three.py")));
    }
    repo.base.remove("a/test_new.py");
    repo.head = Some("c1".into());
    repo
}

macro_rules! prove_cases {
    ($( $name:ident: ($full:expr, $undeclared:expr, $case:ident) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let repo = repo_with_receipt($full, $undeclared);
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
                prove_cases!(@assert $case, report);
            }
        )+
    };
    (@assert runs_new, $report:ident) => {
        assert!(ran(&$report).contains(&id("a/test_new.py")), "{}", $report.text());
        assert_eq!($report.exit, 0, "{}", $report.text());
        assert!(!$report.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("holds")), "{}", $report.text());
    };
    (@assert leaves_unreached, $report:ident) => {
        assert!(!ran(&$report).contains(&id("a/test_three.py")), "{}", $report.text());
        assert!(!$report.answered.iter().any(|(case, _)| case.id == id("a/test_three.py")), "{}", $report.text());
    };
    (@assert holds_complete, $report:ident) => {
        assert!(ran(&$report).is_empty(), "{}", $report.text());
        assert_eq!($report.exit, 0, "{}", $report.text());
        assert!($report.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("(every test")), "{}", $report.text());
    };
}

prove_cases! {
    incomplete_receipt_runs_new_declared_test: (false, false, runs_new),
    incomplete_receipt_leaves_unreached_test_alone: (false, false, leaves_unreached),
    complete_receipt_holds_without_running: (true, false, holds_complete),
    incomplete_receipt_runs_undeclared_file_at_its_undeclared_level: (false, true, runs_new),
}

#[test]
fn reached_file_runs_unheld_sibling_of_held_test() {
    let mut repo = Repo::new();
    repo.head = Some("x0".into());
    let held = id("a/test_one.py");
    let sibling = "py:a/test_one.py::test_extra".to_string();
    repo.outcomes.remove(&id("a/test_three.py"));
    repo.states.insert("a/data.py".into(), "1".into());
    repo.base.insert("a/data.py".into(), "1".into());
    repo.reads.insert(held.clone(), vec!["a/data.py".into()]);
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e}: {}", first.text()));
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.outcomes.insert(sibling.clone(), "pass".into());
    repo.outcomes.insert(id("a/test_three.py"), "pass".into());
    repo.edit("a/data.py", "2");
    let (partial, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", partial.text()));
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.complete && receipt.tests.len() == 1 && receipt.tests[0].test == held, "{}", partial.text());
    assert!(!receipt.tests.iter().any(|t| t.test == sibling), "{}", partial.text());
    repo.head = Some("c1".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(ran(&report).contains(&sibling), "{}", report.text());
    assert!(!ran(&report).contains(&held), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == held), "{}", report.text());
}

#[test]
fn held_test_has_no_row_and_is_kept_in_new_receipt() {
    let repo = repo_with_receipt(false, false);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    let held = id("a/test_one.py");
    assert!(!ran(&report).contains(&held), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == held), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == held), "{}", report.text());
    assert!(receipt.tests.iter().any(|t| t.test == id("a/test_new.py")), "{}", report.text());
}

macro_rules! proven_partial_cases {
    ($($name:ident: $repo:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = $repo;
            repo.ting_forbidden = true;
            let (report, proven) = repo.proven("zut", Some("a"));
            proven.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
            assert_eq!(report.exit, 1, "{}", report.text());
            assert!(
                report.receipts.iter().any(|line| line.contains("(the tests it holds, 1 test)."))
                    && report.findings.iter().any(|line| line.contains("its receipt holds 1 test; the rest are not proven")),
                "{}", report.text()
            );
            assert!(!report.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("holds (every test")), "{}", report.text());
        })+
    };
}

proven_partial_cases! {
    proven_partial_with_new_test_reports_only_held_count: repo_with_receipt(false, false),
    proven_partial_without_new_file_reports_only_held_count: {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert!(!receipt.complete && receipt.tests.len() == 1, "{}", report.text());
        repo
    },
}

#[test]
fn incremental_proof_completes_receipt_when_all_listed_tests_hold() {
    let mut repo = Repo::new();
    let one = id("a/test_one.py");
    let three = id("a/test_three.py");
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", first.text()));
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.complete && receipt.tests.iter().any(|t| t.test == one), "{}", first.text());
    assert!(!receipt.tests.iter().any(|t| t.test == three), "{}", first.text());
    repo.edit("a/test_three.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(ran(&report).contains(&three), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == one), "{}", report.text());
    assert!(receipt.tests.iter().any(|t| t.test == three), "{}", report.text());
    assert!(receipt.complete, "{}", report.text());
    let (report, proven) = repo.proven("zut", Some("a"));
    proven.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn partial_receipt_holds_reached_test_when_left_out_test_returns() {
    let mut repo = repo_with_receipt(false, false);
    let held = id("a/test_one.py");
    let left_out = id("a/test_three.py");
    let mut receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    receipt.files.insert("a/test_three.py".into(), "-".into());
    repo.store.save_receipt(&receipt).unwrap();
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(report.findings.iter().any(|line| line.contains("left out tests whose inputs its folder did not hold")), "{}", report.text());
    assert!(ran(&report).contains(&left_out), "{}", report.text());
    assert!(!ran(&report).contains(&held), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == held), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == held), "{}", report.text());
}

#[test]
fn partial_receipt_holds_reached_test_when_ignored_test_is_asked() {
    let mut repo = Repo::new();
    let held = id("a/test_one.py");
    let ignored = id("a/test_three.py");
    let unheld = id("a/test_four.py");
    repo.head = Some("x0".into());
    repo.states.insert("a/test_four.py".into(), "1".into());
    repo.base.insert("a/test_four.py".into(), "1".into());
    repo.declared.push(("a/test_four.py".into(), "zut".into()));
    repo.outcomes.insert(unheld.clone(), "pass".into());
    repo.ignored.push(ignored.clone());
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", first.text()));
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.complete && receipt.tests.iter().any(|t| t.test == held), "{}", first.text());
    assert!(!receipt.tests.iter().any(|t| t.test == unheld), "{}", first.text());
    assert!(!ran(&first).contains(&unheld), "{}", first.text());
    assert!(!first.answered.iter().any(|(case, _)| case.id == unheld), "{}", first.text());
    assert!(!ran(&first).contains(&ignored), "{}", first.text());
    repo.head = Some("c1".into());
    repo.include_ignored = true;
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(report.findings.iter().any(|line| line.contains("ignored tests without a stored pass")), "{}", report.text());
    assert!(ran(&report).contains(&ignored), "{}", report.text());
    assert!(!ran(&report).contains(&held), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == held), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == held), "{}", report.text());
}

#[test]
fn sparse_unheld_test_is_left_out_when_reached() {
    let mut repo = repo_with_receipt(false, false);
    let left_out = id("a/test_three.py");
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.complete && !receipt.tests.iter().any(|t| t.test == left_out));
    repo.sparse.push("a/test_three.py".into());
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(!ran(&report).contains(&left_out), "{}", report.text());
    assert!(!report.answered.iter().any(|(case, _)| case.id == left_out), "{}", report.text());
    assert!(report.left_out.iter().any(|(_, file)| file == "a/test_three.py"), "{}", report.text());
    assert_ne!(report.exit, 0, "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap();
    assert!(receipt.is_none_or(|r| !r.tests.iter().any(|t| t.test == left_out)), "{}", report.text());
}
