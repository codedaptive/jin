// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, SavedRun};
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
            assert_eq!(plan.exit, 4, "{}", plan.text());
            assert_eq!(plan.text().lines().last(),
                Some("tool fault: left-out; slower path: prove in a folder that holds it: a/test_one.py"), "{}", plan.text());
            let (report, proved) = repo.prove("zut", Some("a"), false, $full);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(ran(&report), ["py:a/test_three.py::test_three"], "{}", report.text());
            assert_eq!(report.left_out, [("a/test_one.py".to_string(), "a/test_one.py".to_string())], "{}", report.text());
            assert_eq!(report.exit, $exit, "{}", report.text());
            assert!(report.refusal.is_none(), "{}", report.text());
            assert!(report.text().contains("left out"), "{}", report.text());
            assert!(report.json().contains("\"left_out\""), "{}", report.text());
            if $exit == 4 {
                assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
            }
        })+
    };
}

left_out_file_cases! {
    picked_file_left_out: (false, "pass", 4),
    full_picked_file_left_out: (true, "pass", 4),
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
    assert_eq!(report.exit, 4, "{}", report.text());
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
            let before = repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id());
            repo.sparse = vec!["a/data.py".into()];
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert!(!ran(&report).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", report.text());
            assert_eq!(report.left_out, [("py:a/test_one.py::test_one".to_string(), "a/data.py".to_string())], "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id()), before, "{}", report.text());
        })+
    };
}

read_cases! {
    stored_result_read_left_out_path: true,
    new_run_read_left_out_path: false,
}

#[test]
fn held_failure_reading_a_left_out_path_answers() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.reaches.clear();
    repo.states.insert("a/data.py".into(), "1".into());
    repo.base.insert("a/data.py".into(), "1".into());
    repo.sparse = vec!["a/data.py".into()];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(WT, "a/data.py", "1"),
            Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: Some(1), platform: "test", outcome: "fail", reason: None, output: "failed", caller: "prove", group: None,
    }, &[]).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "fail"), "{}", report.text());
    assert!(!report.ran.iter().any(|r| r.case.id == test), "{}", report.text());
    assert!(!report.left_out.iter().any(|(id, _)| id == &test), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn held_failure_whose_own_file_is_left_out_answers() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.reaches.clear();
    repo.sparse = vec!["a/test_one.py".into()];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: Some(1), platform: "test", outcome: "fail", reason: None, output: "failed", caller: "prove", group: None,
    }, &[]).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "fail"), "{}", report.text());
    assert!(!report.ran.iter().any(|r| r.case.id == test), "{}", report.text());
    assert!(!report.left_out.iter().any(|(id, _)| id == &test), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn stale_failure_reading_a_left_out_path_is_left_out_with_no_receipt() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.reaches.clear();
    for file in ["a/data.py", "a/other.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    repo.sparse = vec!["a/data.py".into()];
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(WT, "a/data.py", "1"), Row::new(WT, "a/other.py", "0")],
        duration_ms: Some(1), platform: "test", outcome: "fail", reason: None, output: "failed", caller: "prove", group: None,
    }, &[]).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.left_out.iter().any(|(id, path)| id == &test && path == "a/data.py"), "{}", report.text());
    assert!(!report.ran.iter().any(|r| r.case.id == test), "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
    let text = report.text();
    let line = text.lines().find(|line| line.starts_with(&format!("left out {test}:"))).unwrap_or("");
    assert!(line.ends_with("; last result: fail"), "{text}");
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
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", first.text());
    repo.sparse.clear();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|test| test == "py:a/test_one.py::test_one"), "{}", report.text());
    assert!(report.left_out.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn stale_names_under_a_left_out_folder() {
    for (detail, expected) in [
        ("1 file differs on disk from the index: b/test_b.py", None),
        ("3 files differ on disk from the index: b/test_b.py, +2 more",
            Some("Ting's index is stale: 3 files differ on disk from the index: b/test_b.py, +2 more")),
    ] {
        let mut repo = Repo::new();
        repo.sparse = vec!["b".into()];
        repo.notes.push(cjin_ting::Note { kind: "stale".into(), detail: detail.into() });
        repo.edit("a/src.py", "2");
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        if let Some(reason) = expected {
            assert_eq!(stand_ins::failed(proved), format!("4:Ting not ready, nothing run: {reason}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"));
            assert!(report.ran.is_empty(), "{}", report.text());
        } else {
            proved.unwrap();
            assert_eq!(report.exit, 0, "{}", report.text());
            assert!(report.wide.is_none());
        }
    }
}

macro_rules! stale_cases {
    ($($name:ident: ($stale:expr, $note:expr, $wide:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = vec!["b/test_b.py".into()];
            repo.stale = $stale.iter().map(|s| s.to_string()).collect();
            repo.notes = vec![cjin_ting::Note { kind: "stale".into(), detail: $note.into() }];
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            let expected: Option<&str> = $wide;
            if let Some(reason) = expected {
                assert_eq!(stand_ins::failed(proved), format!("4:Ting not ready, nothing run: {reason}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"));
                assert!(report.ran.is_empty(), "{}", report.text());
            } else {
                assert!(proved.is_ok(), "{proved:?} {}", report.text());
                assert_eq!(report.exit, 0, "{}", report.text());
                assert!(report.wide.is_none());
                assert_eq!(ran(&report), ["py:a/test_one.py::test_one"], "{}", report.text());
            }
        })+
    };
}

stale_cases! {
    stale_left_out_file_does_not_refuse: (["b/test_b.py"], "1 file differs on disk from the index: b/test_b.py", None),
    stale_held_file_goes_wide: (["a/test_one.py"], "1 file differs on disk from the index: a/test_one.py", Some("Ting's index is stale: a/test_one.py")),
    stale_note_without_files_goes_wide: ([] as [&str; 0], "files differ", Some("Ting's index is stale: files differ")),
}

macro_rules! listing_stale_cases {
    ($($name:ident: ($sparse:expr, $wide:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = $sparse.iter().map(|s| s.to_string()).collect();
            repo.ting_fails = Some((stand_ins::Question::Files, cjin_ting::TingError::NotReady(
                cjin_ting::NotReady::Stale("1 file differs on disk from the index: a/test_three.py".into()))));
            repo.edit("a/test_three.py", "2");
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            let expected: Option<&str> = $wide;
            if let Some(reason) = expected {
                assert_eq!(stand_ins::failed(proved), format!("4:Ting not ready, nothing run: {reason}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"));
                assert!(report.ran.is_empty(), "{}", report.text());
            } else {
                assert!(proved.is_ok(), "{proved:?} {}", report.text());
                assert!(report.wide.is_none(), "{}", report.text());
            }
        })+
    };
}

listing_stale_cases! {
    moved_left_out_file_stale_in_listing_does_not_stop: (["a/test_three.py"], None),
    changed_file_stale_in_listing_goes_wide: ([] as [&str; 0],
        Some("Ting's index is stale: 1 file differs on disk from the index: a/test_three.py")),
}
