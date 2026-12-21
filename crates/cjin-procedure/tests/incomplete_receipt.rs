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
    incomplete_receipt_runs_new_undeclared_test: (false, true, runs_new),
}

#[test]
fn proven_does_not_hold_incomplete_receipt_with_new_test() {
    let repo = repo_with_receipt(false, false);
    let (report, proven) = repo.proven("zut", Some("a"));
    proven.unwrap_or_else(|e| panic!("{e}: {}", report.text()));
    assert!(!report.receipts.iter().any(|line| line.contains("zone:a zut") && line.contains("holds")), "{}", report.text());
}
