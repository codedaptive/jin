// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_rows::{Row, WT};
use cjin_store::{History, Observations, Recorded, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Damage;
mod support;
use support::{both, both_with_damage, damaged, run};

#[test]
fn clear_tests_clears_each_outcome_and_key() {
    for (case, records, count) in [
        ("pass", vec![("k", "pass")], 1),
        ("fail", vec![("k", "fail")], 1),
        ("error", vec![("k", "error")], 1),
        ("skip", vec![("k", "skipped")], 1),
        ("keyless", vec![("", "fail")], 1),
        ("multiple keys and outcomes", vec![("k1", "pass"), ("k2", "fail"), ("", "error")], 3),
    ] {
        both(|store| {
            let ids: Vec<_> = records.iter().map(|(key, outcome)| store.save_run(&run(key, outcome, &[]), &[]).unwrap()).collect();
            let other = store.save_run(&SavedRun { test: "b", ..run("k", "fail", &[]) }, &[]).unwrap();
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), count, "{case}");
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 0, "{case}: repeat");
            assert!(store.observations_of(&["a".into()]).unwrap().is_empty(), "{case}");
            for id in &ids {
                assert!(store.observation_of(id).unwrap().is_none(), "{case}: {id}");
            }
            let remaining = store.observations_of(&["b".into()]).unwrap();
            assert!(matches!(&remaining[&("b".into(), "k".into())][..],
                [Recorded::Read(record)] if record.id == other), "{case}");
            assert!(store.findings().unwrap().is_empty(), "{case}");
        });
    }
    both(|store| {
        store.save_run(&run("k", "pass", &[]), &[]).unwrap();
        store.save_run(&SavedRun { test: "b", ..run("k", "error", &[]) }, &[]).unwrap();
        let kept = store.save_run(&SavedRun { test: "c", ..run("k", "fail", &[]) }, &[]).unwrap();
        assert_eq!(store.clear_tests(&["a".into(), "b".into()]).unwrap(), 2, "multiple tests");
        assert_eq!(store.clear_tests(&["a".into(), "b".into()]).unwrap(), 0, "multiple tests: repeat");
        assert!(store.observations_of(&["a".into(), "b".into()]).unwrap().is_empty());
        assert!(matches!(store.observation_of(&kept).unwrap(), Some(record) if record.id == kept));
        assert!(store.findings().unwrap().is_empty());
    });
}

#[test]
fn clear_tests_counts_only_newly_cleared_records() {
    both(|store| {
        let first = store.save_run(&run("old", "pass", &[]), &[]).unwrap();
        assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 1);
        let second = store.save_run(&run("new", "error", &[]), &[]).unwrap();
        assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 1);
        assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 0);
        assert!(store.observation_of(&first).unwrap().is_none());
        assert!(store.observation_of(&second).unwrap().is_none());
        assert!(store.observations_of(&["a".into()]).unwrap().is_empty());
    });
}

#[test]
fn clear_tests_clears_a_lost_key() {
    for (case, outcome, count) in [("lost pass", "pass", 2), ("lost error", "error", 2)] {
        damaged(case, OpenMode::Write, |store| {
            let inputs = [Row::new(WT, "source", "one")];
            store.save_run(&run("lost", outcome, &inputs), &[]).unwrap();
            store.save_run(&run("other", "fail", &[]), &[]).unwrap();
            store.save_run(&SavedRun { test: "b", ..run("k", "pass", &[]) }, &[]).unwrap();
        }, &[Damage::SetGone { test: "a".into(), key: "lost".into() }], |store| {
            let before = store.observations_of(&["b".into()]).unwrap();
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), count, "{case}");
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 0, "{case}: repeat");
            assert!(store.observations_of(&["a".into()]).unwrap().is_empty(), "{case}");
            assert_eq!(store.observations_of(&["b".into()]).unwrap(), before, "{case}");
            assert!(store.findings().unwrap().is_empty(), "{case}");
        });
    }
}

#[test]
fn clear_tests_clears_an_unreadable_record() {
    for (case, outcome, count) in [("unreadable pass", "pass", 1), ("unreadable error", "error", 1)] {
        both_with_damage(|store, damage, _| {
            let bad = store.save_run(&run("k", outcome, &[]), &[]).unwrap();
            let other = store.save_run(&SavedRun { test: "b", ..run("k", "pass", &[]) }, &[]).unwrap();
            damage(&bad);
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), count, "{case}");
            assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 0, "{case}: repeat");
            assert!(store.observations_of(&["a".into()]).unwrap().is_empty(), "{case}");
            assert!(store.observation_of(&bad).unwrap().is_none(), "{case}");
            assert!(matches!(store.observation_of(&other).unwrap(), Some(record) if record.id == other), "{case}");
            assert!(store.findings().unwrap().is_empty(), "{case}");
        });
    }
}

#[test]
fn clear_tests_clears_database_rows_that_cannot_be_decoded() {
    for (case, damage, count, cleared) in [
        ("unknown outcome", "UPDATE observations SET outcome='bogus' WHERE id=?1", 1, 1),
        ("unreadable time", "UPDATE observations SET time='never' WHERE id=?1", 1, 1),
        ("unreadable key", "UPDATE observations SET key=X'ff' WHERE id=?1", 1, 1),
        ("unreadable test name", "UPDATE observations SET test=X'ff' WHERE id=?1", 0, 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let bad = db.save_run(&run("k", "error", &[]), &[]).unwrap();
        let other = db.save_run(&SavedRun { test: "b", ..run("k", "pass", &[]) }, &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute(damage, [&bad]).unwrap(), 1, "{case}");
        assert_eq!(db.clear_tests(&["a".into()]).unwrap(), count, "{case}");
        assert_eq!(db.clear_tests(&["a".into()]).unwrap(), 0, "{case}: repeat");
        let flags: Vec<i64> = [&bad, &other].into_iter().map(|id| {
            sql.query_row("SELECT forgotten FROM observations WHERE id=?1", [id], |row| row.get(0)).unwrap()
        }).collect();
        assert_eq!(flags, vec![cleared, 0], "{case}");
        assert!(db.observations_of(&["a".into()]).unwrap().is_empty(), "{case}");
        assert!(matches!(db.observation_of(&other).unwrap(), Some(record) if record.id == other), "{case}");
        assert!(db.findings().unwrap().is_empty(), "{case}");
    }
}
