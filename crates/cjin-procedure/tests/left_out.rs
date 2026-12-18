// codechi:test zut
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

macro_rules! held_cases {
    ($($name:ident: ($sparse:expr, $reaches_three:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = $sparse.iter().map(|s| s.to_string()).collect();
            if $reaches_three {
                repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
            }
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(ran(&report), $expected, "{}", report.text());
            assert!(report.left_out.is_empty(), "{}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
        })+
    };
}

held_cases! {
    only_held_tests_picked: (["b/test_b.py"], false, ["py:a/test_one.py::test_one"]),
    whole_tree_unchanged: ([] as [&str; 0], true, ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]),
}

macro_rules! left_out_file_cases {
    ($($name:ident: ($full:expr, $outcome:expr, $exit:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = vec!["a/test_one.py".into()];
            repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
            repo.outcomes.insert(id("a/test_three.py"), $outcome.into());
            repo.edit("a/src.py", "2");
            let (plan, planned) = repo.prove("zut", Some("a"), true, $full);
            assert!(planned.is_ok(), "{planned:?} {}", plan.text());
            assert_eq!(plan.left_out, [("a/test_one.py".to_string(), "a/test_one.py".to_string())], "{}", plan.text());
            let (report, proved) = repo.prove("zut", Some("a"), false, $full);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(ran(&report), ["py:a/test_three.py::test_three"], "{}", report.text());
            assert_eq!(report.left_out, [("a/test_one.py".to_string(), "a/test_one.py".to_string())], "{}", report.text());
            assert_eq!(report.exit, $exit, "{}", report.text());
            assert!(report.refusal.is_none(), "{}", report.text());
            assert!(report.text().contains("left out"), "{}", report.text());
            assert!(report.json().contains("\"left_out\""), "{}", report.text());
            if $exit == 0 {
                let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
                assert!(!receipt.complete, "{}", report.text());
            }
        })+
    };
}

left_out_file_cases! {
    picked_file_left_out: (false, "pass", 0),
    full_picked_file_left_out: (true, "pass", 0),
    full_held_failure_sets_exit: (true, "fail", 1),
}

#[test]
fn left_out_id_picked_by_recorded_read_is_not_gone() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/data.py".into(), "1".into());
    }
    repo.reads.insert(id("a/test_one.py"), vec!["a/data.py".into()]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(ran(&first).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", first.text());
    repo.sparse = vec!["a/test_one.py".into()];
    repo.edit("a/data.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(!ran(&report).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", report.text());
    assert_eq!(report.left_out, [("py:a/test_one.py::test_one".to_string(), "a/test_one.py".to_string())], "{}", report.text());
    assert!(report.refusal.is_none(), "{}", report.text());
    assert!(!report.text().contains("no listing names it"), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

macro_rules! read_cases {
    ($($name:ident: $stored:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data.py".into(), "1".into());
            }
            repo.reads.insert(id("a/test_one.py"), vec!["a/src.py".into(), "a/data.py".into()]);
            if $stored {
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                assert!(proved.is_ok(), "{proved:?} {}", first.text());
                assert!(ran(&first).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", first.text());
            }
            repo.sparse = vec!["a/data.py".into()];
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert!(!ran(&report).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", report.text());
            assert_eq!(report.left_out, [("py:a/test_one.py::test_one".to_string(), "a/data.py".to_string())], "{}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            assert!(!receipt.tests.iter().any(|test| test.test == "py:a/test_one.py::test_one"), "{}", report.text());
            assert!(!receipt.complete, "{}", report.text());
        })+
    };
}

read_cases! {
    stored_result_read_left_out_path: true,
    new_run_read_left_out_path: false,
}

macro_rules! listed_folder_cases {
    ($($name:ident: ($sparse:expr, $left_out:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            for map in [&mut repo.states, &mut repo.base] {
                map.insert("a/data/x.py".into(), "1".into());
                map.insert("a/data/y.py".into(), "1".into());
            }
            let test = "py:a/test_one.py::test_one";
            repo.lists.insert(test.into(), vec!["a/data".into()]);
            let (first, proved) = repo.prove("zut", Some("a"), false, true);
            assert!(proved.is_ok(), "{proved:?} {}", first.text());
            assert!(ran(&first).iter().any(|t| t == test), "{}", first.text());
            repo.sparse = $sparse.map(String::from).to_vec();
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            if $left_out {
                assert_eq!(report.left_out, [(test.to_string(), "a/data".to_string())], "{}", report.text());
                assert!(!ran(&report).iter().any(|t| t == test), "{}", report.text());
                assert!(!repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete, "{}", report.text());
            } else {
                assert!(report.left_out.is_empty(), "{}", report.text());
                assert!(ran(&report).iter().any(|t| t == test), "{}", report.text());
            }
        })+
    };
}

listed_folder_cases! {
    stored_list_wholly_left_out: (["a/data/x.py", "a/data/y.py"], true),
    stored_list_partly_left_out: (["a/data/x.py"], false),
}

#[test]
fn whole_tree_repicks_test_left_out_by_matching_receipt() {
    let mut repo = Repo::new();
    repo.sparse = vec!["a/test_one.py".into()];
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert_eq!(first.left_out, [("a/test_one.py".to_string(), "a/test_one.py".to_string())], "{}", first.text());
    assert!(!repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete, "{}", first.text());
    repo.sparse.clear();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", report.text());
    assert!(report.left_out.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

macro_rules! stale_cases {
    ($($name:ident: ($stale:expr, $refused:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = vec!["b/test_b.py".into()];
            repo.stale = $stale.iter().map(|s| s.to_string()).collect();
            repo.notes = vec![cjin_ting::Note { kind: "stale".into(), detail: "files differ".into() }];
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            if $refused {
                let error = proved.err().unwrap_or_default();
                assert!(error.starts_with("3:"), "{error} {}", report.text());
                assert!(error.contains("ccting sync"), "{error} {}", report.text());
            } else {
                assert!(proved.is_ok(), "{proved:?} {}", report.text());
                assert_eq!(ran(&report), ["py:a/test_one.py::test_one"], "{}", report.text());
                assert_eq!(report.exit, 0, "{}", report.text());
                assert!(!report.text().contains("ccting sync"), "{}", report.text());
            }
        })+
    };
}

stale_cases! {
    stale_left_out_file_does_not_refuse: (["b/test_b.py"], false),
    stale_held_file_refuses: (["a/test_one.py"], true),
    stale_note_without_files_refuses: ([] as [&str; 0], true),
}
