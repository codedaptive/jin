// codechi:test zit
mod stand_ins;

use cjin_runner::RunError;
use stand_ins::{id, ran, Repo};

fn check(row: &str) {
    let mut repo = Repo::new();
    let file = "a/test_one.py";
    let test = id(file);
    if ["deleted", "answered", "sparse"].contains(&row) {
        if row == "answered" {
            repo.listing_rows = true;
            repo.reads.insert(test.clone(), vec!["a/data.txt".into()]);
        }
        if row == "sparse" {
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data.py".into(), "1".into());
            }
            repo.reads.insert(test.clone(), vec!["a/data.py".into()]);
        }
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(ran(&first).contains(&test), "{row}: {}", first.text());
    }
    match row {
        "deleted" => {
            repo.states.remove(file);
            repo.outcomes.remove(&test);
        }
        "pending" => repo.bounded.push(test.clone()),
        "answered" => repo.uncertain.push(file.into()),
        "sparse" => {
            repo.sparse.push(file.into());
            repo.edit("a/data.py", "2");
        }
        "silent" => repo.silent.push(test.clone()),
        _ => unreachable!(),
    }
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    let internal = report.faults.iter().any(|fault| fault.reason == "internal");
    match row {
        "silent" => {
            assert_eq!(report.exit, 1, "{row}: {}", report.text());
            assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == "error"), "{row}: {}", report.text());
            assert!(!internal, "{row}: {}", report.text());
        }
        "sparse" => {
            assert!(report.left_out.iter().any(|(id, _)| id == &test), "{row}: {}", report.text());
            assert!(!internal, "{row}: {}", report.text());
        }
        _ => {
            assert_ne!(report.exit, 4, "{row}: {}", report.text());
            assert!(!internal, "{row}: {}", report.text());
            match row {
                "deleted" => assert!(!ran(&report).contains(&test), "{row}: {}", report.text()),
                "pending" => assert!(report.pending.iter().any(|(case, _)| case.id == test), "{row}: {}", report.text()),
                "answered" => assert!(report.answered.iter().any(|(case, _)| case.id == test), "{row}: {}", report.text()),
                _ => unreachable!(),
            }
        }
    }
}

macro_rules! rows {
    ($($name:ident: $row:literal),+ $(,)?) => {
        $(#[test] fn $name() { check($row); })+
    };
}

fn gone_case(file: &str, test: &str, swift: bool) {
    let mut repo = Repo::new();
    if swift {
        repo.swift_roots.push("a".into());
    }
    repo.states.insert(file.into(), "1".into());
    repo.base.insert(file.into(), "1".into());
    repo.declared.push((file.into(), "zut".into()));
    repo.inline.insert(test.into(), file.into());
    repo.errors.insert(test.into(), RunError::gone(test));
    repo.edit(file, "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.findings.iter().any(|line| line.starts_with(&format!("dropped {test}:"))), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!ran(&report).contains(&test.to_string()), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "internal"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("ended neither run nor answered")), "{}", report.text());
}

macro_rules! gone_rows {
    ($($name:ident: ($file:literal, $test:literal, $swift:literal)),+ $(,)?) => {
        $(#[test] fn $name() { gone_case($file, $test, $swift); })+
    };
}

gone_rows! {
    a_removed_cargo_target_that_is_gone_is_a_drop: ("a/tests/checkout.rs", "rs:a/test/checkout::works", false),
    an_unlisted_swift_test_that_is_gone_is_a_drop: ("a/Tests/ShopTests/CartTests.swift", "sw:a/Tests/ShopTests/CartTests.swift::ShopTests.CartTests/testCart", true),
}

#[test]
fn a_stop_after_a_test_is_owed_owes_nothing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.stopping.push("prepare".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.stopped, "{}", report.text());
    assert_eq!(report.exit, 5, "{}", report.text());
    assert!(!ran(&report).contains(&id("a/test_one.py")), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "internal"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("ended neither run nor answered")), "{}", report.text());
}

#[test]
fn a_blocked_climb_owes_nothing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let (report, result) = repo.prove("zit", Some("a"), false, false);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == id("a/test_one.py") && run.outcome == "fail"), "{}", report.text());
    assert!(!ran(&report).contains(&id("a/test_two.py")), "{}", report.text());
    assert!(!report.faults.iter().any(|fault| fault.reason == "internal"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("ended neither run nor answered")), "{}", report.text());
}

rows! {
    a_picked_test_with_no_outcome_is_never_a_pass: "silent",
    a_deleted_test_is_a_true_drop: "deleted",
    a_bounded_test_remains_pending: "pending",
    a_spared_test_is_answered: "answered",
    a_sparse_test_is_left_out: "sparse",
}
