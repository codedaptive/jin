// codechi:test zit
mod support;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::SavedRun;
use support::{both, run};

fn receipt(node: &str, code: &str, tests: Vec<HeldTest>, children: &[&str]) -> Receipt {
    Receipt::new(
        node.into(), "zut".into(), code.into(), Default::default(), Default::default(), tests,
        children.iter().map(|id| (id.to_string(), "pass".into())).collect(),
    ).unwrap()
}

#[test]
fn sixth_code_removes_the_oldest_passing_result() {
    both(|db| {
        let mut ids = Vec::new();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6"] {
            ids.push(db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap());
        }
        let second = db.save_run(&run("k6", "pass", &[Row::new(WT, "k6", "k6")])).unwrap();
        assert_eq!(db.output_for(&ids[5]).unwrap().as_deref(), Some("log"));
        assert_eq!(db.output_for(&second).unwrap().as_deref(), Some("log"));
        assert_eq!(db.rows_of("a", "k1").unwrap(), []);
        assert!(!db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k1".into())));
        assert_eq!(db.output_for(&ids[0]).unwrap(), None);
        for (key, id) in ["k2", "k3", "k4", "k5", "k6"].iter().zip(&ids[1..]) {
            assert_eq!(db.rows_of("a", key).unwrap(), [Row::new(WT, *key, *key)]);
            assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), (*key).into())));
            assert_eq!(db.output_for(id).unwrap().as_deref(), Some("log"));
        }
    });
}

#[test]
fn plain_failure_leaves_only_after_a_newer_pass() {
    for (outcome, remains) in [("pass", false), ("fail", true)] {
        both(|db| {
            let rows = [Row::new(WT, "old", "old")];
            let id = db.save_run(&run("k1", "fail", &rows)).unwrap();
            db.save_run(&run("k2", outcome, &[Row::new(WT, "k2", "k2")])).unwrap();
            assert_eq!(db.rows_of("a", "k1").unwrap(), rows);
            assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
            for key in ["k3", "k4", "k5", "k6", "k7"] {
                db.save_run(&run(key, outcome, &[Row::new(WT, key, key)])).unwrap();
            }
            assert_eq!(db.output_for(&id).unwrap().is_some(), remains, "newer outcome={outcome}");
            assert_eq!(!db.rows_of("a", "k1").unwrap().is_empty(), remains, "newer outcome={outcome}");
        });
    }
}

#[test]
fn errors_and_disputes_stay_until_forgotten() {
    for (key, outcomes) in [("error", &["error"][..]), ("dispute", &["pass", "fail"][..])] {
        both(|db| {
            let rows = [Row::new(WT, key, "old")];
            let ids: Vec<_> = outcomes.iter().map(|outcome| db.save_run(&run(key, outcome, &rows)).unwrap()).collect();
            for newer in ["k1", "k2", "k3", "k4", "k5"] {
                db.save_run(&run(newer, "pass", &[Row::new(WT, newer, newer)])).unwrap();
            }
            assert_eq!(db.rows_of("a", key).unwrap(), rows, "{key}");
            let observations = db.observations_of(&["a".into()]).unwrap();
            for id in &ids {
                assert!(observations[&("a".into(), key.into())].iter().any(|o| &o.id == id), "{key}");
                assert_eq!(db.output_for(id).unwrap().as_deref(), Some("log"), "{key}");
            }
            db.forget_test("a", &[key.into()]).unwrap();
            db.save_run(&run("k6", "pass", &[Row::new(WT, "k6", "k6")])).unwrap();
            assert_eq!(db.rows_of("a", key).unwrap(), [], "{key}");
            assert!(!db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), key.into())), "{key}");
            for id in &ids {
                assert_eq!(db.output_for(id).unwrap(), None, "{key}");
            }
        });
    }
}

#[test]
fn expired_skip_error_is_removed_but_real_error_stays() {
    both(|db| {
        let skipped = db.save_run(&SavedRun {
            output: "the test was skipped when run",
            ..run("skip", "error", &[Row::new(WT, "skip", "skip")])
        }).unwrap();
        let error = db.save_run(&SavedRun {
            output: "boom",
            ..run("error", "error", &[Row::new(WT, "error", "error")])
        }).unwrap();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6"] {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
        }
        assert_eq!(db.output_for(&skipped).unwrap(), None);
        assert_eq!(db.output_for(&error).unwrap().as_deref(), Some("boom"));
    });
}

#[test]
fn receipt_holds_its_exact_result_beyond_five_newer_codes() {
    both(|db| {
        let id = db.save_run(&run("k1", "pass", &[Row::new(WT, "k1", "k1")])).unwrap();
        let receipt = Receipt::new(
            "repo".into(), "zut".into(), "code".into(),
            [("a.rs".to_string(), "code".to_string())].into(), Default::default(),
            vec![HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() }],
            Default::default(),
        ).unwrap();
        db.save_receipt(&receipt).unwrap();
        let mut unheld = String::new();
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
            let saved = db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
            if key == "k2" { unheld = saved; }
        }
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
        assert_eq!(db.rows_of("a", "k1").unwrap(), [Row::new(WT, "k1", "k1")]);
        assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k1".into())));
        assert_eq!(db.output_for(&unheld).unwrap(), None);
    });
}

#[test]
fn sixth_receipt_code_removes_the_oldest_receipt() {
    both(|db| {
        let mut ids = Vec::new();
        for code in ["c1", "c2", "c3", "c4", "c5", "c6"] {
            ids.push(db.save_receipt(&receipt("n", code, vec![], &[])).unwrap());
        }
        assert_eq!(db.receipt_for("n", "zut", "c1").unwrap(), None);
        assert_eq!(db.receipt(&ids[0]).unwrap(), None);
        for (code, id) in ["c2", "c3", "c4", "c5", "c6"].iter().zip(&ids[1..]) {
            assert!(db.receipt_for("n", "zut", code).unwrap().is_some(), "{code}");
            assert!(db.receipt(id).unwrap().is_some(), "{code}");
        }
    });
}

#[test]
fn kept_parent_pins_an_old_child_receipt() {
    both(|db| {
        let child = db.save_receipt(&receipt("child", "c1", vec![], &[])).unwrap();
        let parent = db.save_receipt(&receipt("n", "parent", vec![], &[&child])).unwrap();
        let mut unheld = String::new();
        for code in ["c2", "c3", "c4", "c5", "c6", "c7"] {
            let id = db.save_receipt(&receipt("child", code, vec![], &[])).unwrap();
            if code == "c2" { unheld = id; }
        }
        assert!(db.receipt(&parent).unwrap().is_some());
        assert!(db.receipt(&child).unwrap().is_some());
        assert!(db.receipt_for("child", "zut", "c1").unwrap().is_some());
        assert_eq!(db.receipt(&unheld).unwrap(), None);
    });
}

#[test]
fn removing_a_parent_releases_only_children_without_a_kept_parent() {
    both(|db| {
        let id = db.save_run(&run("old", "pass", &[Row::new(WT, "old", "old")])).unwrap();
        let held = HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() };
        let released = db.save_receipt(&receipt("child", "a", vec![held], &[])).unwrap();
        let pinned = db.save_receipt(&receipt("child", "b", vec![], &[])).unwrap();
        let parent = db.save_receipt(&receipt("parent", "old", vec![], &[&released, &pinned])).unwrap();
        for code in ["1", "2", "3", "4", "5"] {
            db.save_run(&run(code, "pass", &[Row::new(WT, code, code)])).unwrap();
            db.save_receipt(&receipt("child", code, vec![], &[])).unwrap();
        }
        for code in ["1", "2", "3", "4"] {
            db.save_receipt(&receipt("parent", code, vec![], &[])).unwrap();
        }
        assert!(db.receipt(&released).unwrap().is_some());
        assert!(db.output_for(&id).unwrap().is_some());
        db.save_receipt(&receipt("parent", "5", vec![], &[&pinned])).unwrap();
        assert_eq!(db.receipt(&parent).unwrap(), None);
        assert_eq!(db.receipt(&released).unwrap(), None);
        assert_eq!(db.output_for(&id).unwrap(), None);
        assert!(db.receipt(&pinned).unwrap().is_some());
    });
}

#[test]
fn removing_a_receipt_removes_the_old_result_only_it_held() {
    both(|db| {
        let id = db.save_run(&run("k1", "pass", &[Row::new(WT, "k1", "k1")])).unwrap();
        let held = HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() };
        let old = db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6"] {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
        }
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
        for code in ["c2", "c3", "c4", "c5", "c6"] {
            db.save_receipt(&receipt("n", code, vec![], &[])).unwrap();
        }
        assert_eq!(db.output_for(&id).unwrap(), None);
        assert_eq!(db.rows_of("a", "k1").unwrap(), []);
        assert_eq!(db.receipt(&old).unwrap(), None);
    });
}

#[test]
fn releasing_a_pass_leaves_an_unrelated_forgotten_error() {
    both(|db| {
        let error = db.save_run(&run("k1", "error", &[Row::new(WT, "k1", "k1")])).unwrap();
        let pass = db.save_run(&run("k2", "pass", &[Row::new(WT, "k2", "k2")])).unwrap();
        let held = HeldTest { test: "a".into(), result: pass.clone(), outcome: "pass".into() };
        let old = db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
        for key in ["k3", "k4", "k5", "k6", "k7"] {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
        }
        db.forget_test("a", &["k1".into()]).unwrap();
        for code in ["c2", "c3", "c4", "c5", "c6"] {
            db.save_receipt(&receipt("n", code, vec![], &[])).unwrap();
        }
        assert_eq!(db.receipt(&old).unwrap(), None);
        assert_eq!(db.output_for(&pass).unwrap(), None);
        assert_eq!(db.output_for(&error).unwrap().as_deref(), Some("log"));
    });
}

#[test]
fn group_lives_only_while_a_kept_set_reaches_it() {
    for keep_other in [true, false] {
        both(|db| {
            let members = [Row::new(WT, "member", "m")];
            let rows = [Row::new(GROUP, "g", "v")];
            let old = db.save_run(&SavedRun { group: Some(("g", "v", &members)), ..run("k1", "pass", &rows) }).unwrap();
            if keep_other {
                db.save_run(&SavedRun { test: "b", ..run("kept", "pass", &rows) }).unwrap();
            }
            for key in ["k2", "k3", "k4", "k5", "k6"] {
                db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
            }
            let groups = db.groups_of(&[("g".into(), "v".into())]).unwrap();
            if keep_other {
                assert_eq!(groups.get(&("g".into(), "v".into())), Some(&members.to_vec()));
            } else {
                assert!(groups.is_empty());
            }
            assert_eq!(db.output_for(&old).unwrap(), None, "keep_other={keep_other}");
        });
    }
}
