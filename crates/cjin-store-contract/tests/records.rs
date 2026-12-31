// codechi:test rit
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Invocation, SavedRun};
mod support;
use support::{both, both_kinds, run};
#[test]
fn skipped_error_does_not_dispute_a_pass() {
    both_kinds(|_, db| {
        for (test, output, skipped) in [
            ("sw:skip_message", "the test was skipped when run, so it proves nothing", true),
            ("sw:pytest_skip", "the runner did not run exactly one test: 1 skipped", true),
            ("sw:real_error", "boom", false),
        ] {
            let pass = db.save_run(&SavedRun { test, ..run("k", "pass", &[]) }, &[]).unwrap();
            let receipt = |code: &str| Receipt::new(
                test.into(), "zut".into(), code.into(),
                [("a.rs".into(), code.into())].into(), [("/data/x".into(), "9".into())].into(),
                vec![HeldTest { test: test.into(), result: pass.clone(), outcome: "pass".into() }],
                vec![],
            ).unwrap();
            let id = db.save_receipt(&receipt("h")).unwrap();
            db.save_runs_made_with(&[SavedRun { test, output, ..run("k", "error", &[]) }],
                "swift-run", "", &[("tool".into(), "1".into())], &[]).unwrap();
            assert_eq!(db.receipt(&id).unwrap().is_some(), skipped, "receipt: {test}");
            assert_eq!(db.unsettled_among(&[test.into()]).unwrap().contains(test), !skipped, "unsettled: {test}");
            let saved = db.save_receipt(&receipt("other"));
            if skipped {
                assert!(saved.is_ok(), "new receipt: {test}: {saved:?}");
            } else {
                assert!(saved.is_err_and(|err| err.starts_with(cjin_store::REFUSED_RECEIPT)), "new receipt: {test}");
            }
        }
    });
}

#[test]
fn registration_and_reverse_index() {
    both(|db| {
        let rows = [Row::new(WT, "x", "h"), Row::new(GROUP, "g", "v")];
        let members = [Row::new(WT, "y", "h")];
        let mut saved = run("k", "pass", &rows);
        saved.group = Some(("g", "v", &members));
        db.save_run(&saved, &[]).unwrap();
        assert_eq!(db.groups_of(&[("g".into(), "v".into())]).unwrap()[&("g".into(), "v".into())], members);
        assert!(db.groups_of(&[("g".into(), "other".into())]).unwrap().is_empty());
        assert_eq!(cjin_store::groups_for(db, &rows).unwrap().len(), 1);
        assert_eq!(db.registrations_of(&["a".into()]).unwrap().duration_ms["a"], Some(42));
        assert_eq!(db.rows_of("a", "k").unwrap().len(), 2);
        let readers = [("a".to_string(), "k".to_string())].into();
        for path in ["x", "y"] {
            assert_eq!(db.tests_for_paths(path, Some("h")).unwrap(), readers);
            assert!(db.tests_for_paths(path, Some("wrong")).unwrap().is_empty());
        }
    })
}
#[test]
fn inventories_are_scoped_by_source() {
    both(|db| {
        let rows = [Row::new(WT, "file", "v")];
        db.save_inventory_needing("src", "key", &rows, &["a".into()], &["skip".into()], None, &[("a".into(), "tests/a.py".into())]).unwrap();
        db.save_failed_inventory("src", "failed", &rows, "boom").unwrap();
        assert!(db.inventories_of("other").unwrap().is_empty());
        let inventories = db.inventories_of("src").unwrap();
        assert_eq!(inventories.len(), 2);
        let inv = inventories.iter().find(|inventory| inventory.key == "key").unwrap();
        assert_eq!(inv.key, "key");
        assert_eq!(inv.rows, rows);
        assert_eq!(inv.tests, ["a"]);
        assert_eq!(inv.ignored, ["skip"]);
        assert_eq!(inv.test_files, [("a".to_string(), "tests/a.py".to_string())]);
    })
}
#[test]
fn inventory_keeps_its_needs_features_map() {
    both(|db| {
        for (source, expected) in [
            ("map", Some([("kit::seams".into(), "kit/tests".into()), ("app::slow".into(), "app/tests/slow".into())].into())),
            ("empty", Some(std::collections::BTreeMap::new())),
            ("none", None),
        ] {
            db.save_inventory_needing(source, "key", &[], &["a".into()], &["skip".into()], expected.as_ref(), &[("a".into(), "tests/a.py".into())]).unwrap();
            let inv = db.inventories_of(source).unwrap().pop().unwrap();
            assert_eq!(inv.tests, ["a"], "{source}");
            assert_eq!(inv.ignored, ["skip"], "{source}");
            assert_eq!(inv.needs_features, expected, "{source}");
            assert_eq!(inv.test_files, [("a".to_string(), "tests/a.py".to_string())], "{source}");
        }
    })
}
#[test]
fn feedback_replaces_and_findings_append() {
    both(|db| {
        use cjin_store::Finding;
        let tests = ["test".into()];
        let entries: Vec<_> = ["old", "new"].into_iter().flat_map(|message| [
            Finding::Feedback { kind: "slow", tests: &tests, message: message.into() },
            Finding::Event { kind: "error", test: "test", files: vec![], message: message.into() },
        ]).collect();
        db.save_findings(&entries).unwrap();
        db.save_feedback("slow", &tests, "newer").unwrap();
        db.save_feedback("slow", &["other".into()], "kept").unwrap();
        let found = db.findings().unwrap();
        assert_eq!(found.len(), 4);
        assert!(found.contains(&("slow".into(), "newer".into())));
        assert!(found.contains(&("slow".into(), "kept".into())));
        assert!(!found.contains(&("slow".into(), "new".into())));
        assert!(!found.contains(&("slow".into(), "old".into())));
        assert!(found.contains(&("error".into(), "old".into())));
        assert!(found.contains(&("error".into(), "new".into())));
        db.save_invocation(&Invocation {
            caller: "c",
            kind: "prove",
            reason: "",
            picked: 1,
            answered: 0,
            ran: 1,
            refused: 0,
            seconds: 1,
        })
        .unwrap();
    })
}

#[test]
fn readers_are_found_by_the_kind_of_row_they_recorded() {
    both(|db| {
        let rows = [Row::new(cjin_rows::STAT, "new.py", "-"), Row::new(cjin_rows::LIST, "suite", "names"), Row::new(WT, "x", "h")];
        db.save_run(&run("k", "pass", &rows), &[]).unwrap();
        let readers: std::collections::BTreeSet<_> = [("a".to_string(), "k".to_string())].into();
        assert_eq!(db.readers(cjin_rows::STAT, "new.py").unwrap(), readers);
        assert_eq!(db.readers(cjin_rows::LIST, "suite").unwrap(), readers);
        assert_eq!(db.readers(WT, "x").unwrap(), readers);
        assert!(db.readers(WT, "new.py").unwrap().is_empty());
        assert!(db.tests_for_paths("new.py", None).unwrap().is_empty());
    })
}
