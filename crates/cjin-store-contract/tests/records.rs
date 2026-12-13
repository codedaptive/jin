use cjin_rows::{Row, GROUP, WT};
use cjin_store::Invocation;
mod support;
use support::{both, run};
#[test]
fn registration_and_reverse_index() {
    both(|db| {
        let rows = [Row::new(WT, "x", "h"), Row::new(GROUP, "g", "v")];
        let members = [Row::new(WT, "y", "h")];
        let mut saved = run("k", "pass", &rows);
        saved.group = Some(("g", "v", &members));
        db.save_run(&saved).unwrap();
        assert_eq!(db.all_groups().unwrap()[&("g".into(), "v".into())], members);
        assert_eq!(db.all_registrations().unwrap().duration_ms["a"], 42);
        assert_eq!(db.rows_of("a", "k").unwrap().len(), 2);
        assert!(db.changed_registrations(&|r| r.hash.clone()).unwrap().is_empty());
        let changed = db.changed_registrations(&|_| "-".into()).unwrap();
        assert_eq!(changed.len(), 1);
        for path in ["x", "y"] {
            assert_eq!(db.tests_for_paths(path, Some("h")).unwrap(), changed);
            assert!(db.tests_for_paths(path, Some("wrong")).unwrap().is_empty());
        }
    })
}
#[test]
fn inventory_and_platform_are_scoped() {
    both(|db| {
        let rows = [Row::new(WT, "file", "v")];
        db.save_inventory("src", "key", &rows, &["a".into()], &["skip".into()]).unwrap();
        assert!(db.inventories_of("other").unwrap().is_empty());
        let inv = db.inventories_of("src").unwrap().pop().unwrap();
        assert_eq!(inv.key, "key");
        assert_eq!(inv.rows, rows);
        assert_eq!(inv.tests, ["a"]);
        assert_eq!(inv.ignored, ["skip"]);
        db.set_recorded("p", 1).unwrap();
        assert!(db.is_recorded("p").unwrap());
        assert!(!db.is_recorded("q").unwrap());
    })
}
#[test]
fn feedback_replaces_and_findings_append() {
    both(|db| {
        for m in ["old", "new"] {
            db.save_feedback("slow", &["test".into()], m).unwrap();
            db.save_finding("error", "test", &[], m).unwrap();
        }
        let found = db.findings().unwrap();
        assert_eq!(found.len(), 3);
        assert!(found.contains(&("slow".into(), "new".into())));
        assert!(!found.contains(&("slow".into(), "old".into())));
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
