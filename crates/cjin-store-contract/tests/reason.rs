// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_rows::Reason;
use cjin_store::{damaged_records, Observations, Recorded, RecordTime, SavedRun, StoredOutcome};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::{Damage, Memory};
use support::{both, both_with_damage, run};

#[test]
fn output_for_unreadable_id() {
    support::both_with_id_damage(|store, damage, _, _| {
        let damaged = store.save_run(&SavedRun { output: "output A", ..run("a", "pass", &[]) }, &[]).unwrap();
        let intact = store.save_run(&SavedRun { output: "output B", ..run("b", "pass", &[]) }, &[]).unwrap();
        damage(&damaged);
        assert_eq!(store.output_for(&damaged).unwrap(), None);
        assert_eq!(store.output_for(&intact).unwrap().as_deref(), Some("output B"));
    });
}

#[test]
fn reason_kept() {
    for (case, outcome, saved, expected) in [
        ("exit", "fail", Some(Reason::Exit(3)), Some(Reason::Exit(3))),
        ("skip", "skipped", Some(Reason::Exit(3)), None),
    ] {
        both(|store| {
            let id = store.save_run(&SavedRun { reason: saved.clone(), ..run("k", outcome, &[]) }, &[]).unwrap();
            let history = store.observations_of(&["a".into()]).unwrap();
            let rows = &history[&(String::from("a"), String::from("k"))];
            assert_eq!(rows.len(), 1, "{case}");
            let Recorded::Read(record) = &rows[0] else { panic!("{case}: expected readable") };
            assert_eq!(record.id, id, "{case}");
            assert_eq!(record.reason, expected, "{case}");
            let record = store.observation_of(&id).unwrap().unwrap();
            assert_eq!(record.reason, expected, "{case}");
        });
    }
}

#[test]
fn observations_of_damaged_history() {
    for (case, count, damaged, order) in [
        ("older", 2, vec![0], vec![0]),
        ("newest", 2, vec![1], vec![1]),
        ("two", 3, vec![0, 2], vec![2, 0]),
    ] {
        both_with_damage(|store, damage, tick| {
            let mut ids = Vec::new();
            for _ in 0..count {
                ids.push(store.save_run(&run("k", "fail", &[]), &[]).unwrap());
                tick();
            }
            let times: Vec<_> = ids.iter().map(|id| store.observation_of(id).unwrap().unwrap().time).collect();
            for position in &damaged { damage(&ids[*position]); }
            let history = store.observations_of(&["a".into()]).unwrap();
            let rows = &history[&(String::from("a"), String::from("k"))];
            assert_eq!(rows.len(), count, "{case}");
            for (i, record) in rows.iter().enumerate() {
                match record {
                    Recorded::Read(row) => { assert!(!damaged.contains(&i), "{case}"); assert_eq!(row.id, ids[i], "{case}"); }
                    Recorded::Damaged(row) => {
                        assert!(damaged.contains(&i), "{case}");
                        assert_eq!(row.id, ids[i], "{case}");
                        assert_eq!(row.time, times[i], "{case}");
                        assert_eq!(row.reason, "its reason is not text", "{case}");
                    }
                }
            }
            assert_eq!(damaged_records(rows).iter().map(|r| &r.id).collect::<Vec<_>>(), order.iter().map(|i| &ids[*i]).collect::<Vec<_>>(), "{case}");
            assert_eq!(matches!(rows.last(), Some(Recorded::Damaged(_))), damaged.contains(&(count - 1)), "{case}");
        });
    }
}

#[test]
fn observations_of_equal_time() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let bad = db.save_run(&run("k", "fail", &[]), &[]).unwrap();
    let good = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=100 WHERE id IN (?1, ?2)", (&bad, &good)).unwrap(), 2);
    assert_eq!(sql.execute("UPDATE observations SET reason=X'00' WHERE id=?1", [&bad]).unwrap(), 1);
    let history = db.observations_of(&["a".into()]).unwrap();
    let rows = &history[&(String::from("a"), String::from("k"))];
    assert!(matches!(&rows[..], [Recorded::Read(a), Recorded::Damaged(b)] if a.id == good && b.id == bad && b.time == RecordTime::At(100)));
}

#[test]
fn forget_test_leaves_damaged_records() {
    both_with_damage(|store, damage, tick| {
        let bad = store.save_run(&run("k", "fail", &[]), &[]).unwrap();
        tick();
        let pass = store.save_run(&run("k", "pass", &[]), &[]).unwrap();
        damage(&bad);
        assert_eq!(store.forget_test("a", &["k".into()], None).unwrap(), 0);
        let history = store.observations_of(&["a".into()]).unwrap();
        let rows = &history[&(String::from("a"), String::from("k"))];
        assert!(matches!(&rows[..], [Recorded::Damaged(r), Recorded::Read(p)] if r.id == bad && p.id == pass));
    });
}

#[test]
fn save_runs_replacing_unreadable() {
    for (outcome, retained) in [("pass", false), ("skipped", true)] {
        both_with_damage(|store, damage, tick| {
            let bad = store.save_run(&run("k", "fail", &[]), &[]).unwrap();
            damage(&bad);
            tick();
            let saved = store.save_runs_replacing(&[run("k", outcome, &[])], "cargo", "root", &[], &[("a".into(), vec!["k".into()])], &[], &[]).unwrap();
            let history = store.observations_of(&["a".into()]).unwrap();
            let rows = &history[&(String::from("a"), String::from("k"))];
            assert_eq!(rows.iter().any(|r| matches!(r, Recorded::Damaged(d) if d.id == bad)), retained, "{outcome}");
            assert!(rows.iter().any(|r| matches!(r, Recorded::Read(d) if d.id == saved[0])), "{outcome}");
        });
    }
}

#[test]
fn observations_of_bad_cells() {
    for (case, statement, why) in [
        ("blob reason", "UPDATE observations SET reason=X'00' WHERE id=?1", "its reason is not text"),
        ("unknown reason", "UPDATE observations SET reason='Exit 3' WHERE id=?1", "its reason is not one Jin writes"),
        ("blob output", "UPDATE outputs SET text=X'00' WHERE id=?1", "its output cannot be decoded"),
        ("missing output", "DELETE FROM outputs WHERE id=?1", "its output cannot be read"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let good = db.save_run(&run("k", "fail", &[]), &[]).unwrap();
        let bad = db.save_run(&run("k", "fail", &[]), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=100 WHERE id=?1", [&good]).unwrap(), 1);
        assert_eq!(sql.execute("UPDATE observations SET time=200 WHERE id=?1", [&bad]).unwrap(), 1);
        assert_eq!(sql.execute(statement, [&bad]).unwrap(), 1, "{case}");
        let history = db.observations_of(&["a".into()]).unwrap();
        let rows = &history[&(String::from("a"), String::from("k"))];
        assert!(matches!(&rows[..], [Recorded::Read(a), Recorded::Damaged(b)] if a.id == good && b.id == bad && b.reason == why && b.time == RecordTime::At(200)), "{case}");
        assert_eq!(db.observation_of(&bad).unwrap().unwrap().outcome, StoredOutcome::Damaged(why.into()), "{case}");
    }
}

#[test]
fn observations_of_memory_unreadable_output() {
    let store = Memory::default();
    let id = store.save_run(&run("k", "error", &[]), &[]).unwrap();
    assert!(store.lose(Damage::Unreadable { id: id.clone(), reason: "its output cannot be decoded".into() }).unwrap());
    let history = store.observations_of(&["a".into()]).unwrap();
    assert!(matches!(&history[&(String::from("a"), String::from("k"))][..], [Recorded::Damaged(r)] if r.id == id && r.reason == "its output cannot be decoded"));
    assert_eq!(store.observation_of(&id).unwrap().unwrap().outcome, StoredOutcome::Damaged("its output cannot be decoded".into()));
}

#[test]
fn lose_unknown_record() {
    let store = Memory::default();
    assert_eq!(store.lose(Damage::Unreadable { id: "absent".into(), reason: "its output cannot be decoded".into() }), Ok(false));
}

#[test]
fn unsettled_among_unreadable_error_output() {
    let memory = Memory::default();
    let id = memory.save_run(&SavedRun { output: "the test was skipped when run, so it proves nothing", ..run("k", "error", &[]) }, &[]).unwrap();
    assert!(memory.lose(Damage::Unreadable { id, reason: "its output cannot be decoded".into() }).unwrap());
    assert_eq!(memory.unsettled_among(&["a".into()]).unwrap(), [String::from("a")].into());
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let id = db.save_run(&SavedRun { output: "the test was skipped when run, so it proves nothing", ..run("k", "error", &[]) }, &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE outputs SET text=X'00' WHERE id=?1", [&id]).unwrap(), 1);
    assert_eq!(db.unsettled_among(&["a".into()]).unwrap(), [String::from("a")].into());
}

