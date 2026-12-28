// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{History, Live, Observations, Prune, Receipts, Store, StoredOutcome, Unread, UnreadKind};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, prune, run, start};

fn live() -> Prune {
    Prune { live: Some(Live { folders: vec!["/work/a".into()], commits: vec![] }), ..prune() }
}

fn damaged_case(statement: &str, check: impl FnOnce(&dyn Store, &dyn Store, &str, &str)) {
    let dir = tempfile::tempdir().unwrap();
    let earlier = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
    earlier.start_call(&start(1, 1, "/work/a")).unwrap();
    let prior = earlier.save_run(&run("prior", "pass", &[])).unwrap();
    earlier.close_call(None).unwrap();
    call.start_call(&start(2, 2, "/work/a")).unwrap();
    let held = call.save_run(&run("held", "pass", &[])).unwrap();
    for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[])).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute(statement, []).unwrap(), 1);
    check(&call, &other, &prior, &held);
}

macro_rules! damaged_rows {
    ($(($case:ident, $sql:literal, $reason:literal)),+ $(,)?) => {$(
        #[test]
        fn $case() {
            damaged_case($sql, |call, _, _, _| {
                call.unclosed_calls().unwrap();
                call.unclosed_calls().unwrap();
                call.save_run(&run("later", "pass", &[])).unwrap();
                call.prune_all(&live()).unwrap();
                assert_eq!(call.close_call(None), Ok(()));
                assert_eq!(call.unread_calls(), vec![Unread {
                    kind: UnreadKind::CallRecord, name: "2".into(), reason: $reason.into(),
                }]);
            });
        }
    )+};
}

damaged_rows!(
    (folder_blob, "UPDATE calls SET folder=X'ff' WHERE id=2", "its folder cannot be read"),
    (folder_null, "UPDATE calls SET folder=NULL WHERE id=2", "it has no folder"),
    (started_blob, "UPDATE calls SET started_ms=X'ff' WHERE id=2", "its start time cannot be read"),
    (last_write_blob, "UPDATE calls SET last_write=X'ff' WHERE id=2", "its last write time cannot be read"),
);

#[test]
fn a_call_record_damaged_two_ways_is_named_once_with_both_reasons_in_column_order() {
    let dir = tempfile::tempdir().unwrap();
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    call.start_call(&start(1, 1, "/work/a")).unwrap();
    call.save_run(&run("held", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE calls SET folder=X'ff' WHERE id=1", []).unwrap(), 1);
    call.unclosed_calls().unwrap();
    assert_eq!(sql.execute("UPDATE calls SET folder='/work/a', started_ms=X'ff' WHERE id=1", []).unwrap(), 1);
    call.unclosed_calls().unwrap();
    call.unclosed_calls().unwrap();
    assert_eq!(call.unread_calls(), vec![
        Unread { kind: UnreadKind::CallRecord, name: "1".into(), reason: "its start time cannot be read; its folder cannot be read".into() },
    ]);
}

#[test]
fn non_integer_call_id_is_not_named() {
    let dir = tempfile::tempdir().unwrap();
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    call.start_call(&start(2, 2, "/work/a")).unwrap();
    call.save_run(&run("held", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TABLE damaged_calls AS SELECT * FROM calls; DROP TABLE calls; ALTER TABLE damaged_calls RENAME TO calls;").unwrap();
    assert_eq!(sql.execute("UPDATE calls SET id='not-an-id' WHERE id=1", []).unwrap(), 1);
    call.unclosed_calls().unwrap();
    call.unclosed_calls().unwrap();
    call.save_run(&run("later", "pass", &[])).unwrap();
    call.prune_all(&live()).unwrap();
    assert_eq!(call.close_call(None), Ok(()));
    assert_eq!(call.unread_calls(), vec![]);
}

#[test]
fn damaged_written_hold_is_named_on_the_call_handle_and_gone_after_the_call_ages_out() {
    damaged_case("UPDATE holds SET id=X'ff' WHERE holder='call' AND name='2' AND what='written'", |call, other, prior, held| {
        let later = call.save_run(&run("later", "pass", &[])).unwrap();
        assert_eq!(other.observation_of(&later).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        assert_eq!(call.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 2 written".into(), reason: "its time cannot be read".into(),
        }]);
        for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[])).unwrap(); }
        other.prune_all(&live()).unwrap();
        other.prune_all(&live()).unwrap();
        assert_eq!(other.unread_calls(), vec![]);
        assert_eq!(other.observation_of(held).unwrap(), None);
        assert_eq!(call.close_call(None), Ok(()));
        other.prune_all(&live()).unwrap();
        assert_eq!(other.observation_of(prior).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        assert_eq!(call.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 2 written".into(), reason: "its time cannot be read".into(),
        }]);
    });
}

#[test]
fn save_after_damaged_written_hold_is_pruned_does_not_settle() {
    damaged_case("UPDATE holds SET id=X'ff' WHERE holder='call' AND name='2' AND what='written'", |call, other, prior, held| {
        other.prune_all(&live()).unwrap();
        other.prune_all(&live()).unwrap();
        assert_eq!(other.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 2 written".into(), reason: "its time cannot be read".into(),
        }]);
        assert_eq!(other.observation_of(held).unwrap(), None);
        let later = call.save_run(&run("later", "pass", &[])).unwrap();
        assert_eq!(other.observation_of(&later).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[])).unwrap(); }
        assert_eq!(call.close_call(None), Ok(()));
        other.prune_all(&live()).unwrap();
        assert_eq!(other.observation_of(prior).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        assert_eq!(other.observation_of(&later).unwrap(), None);
    });
}

#[test]
fn trimming_a_damaged_call_names_nothing() {
    for (label, damage) in [("folder", "folder=X'ff'"), ("blob", "id=X'ff'"), ("text", "id='not-an-id'"), ("null", "id=NULL")] {
        let dir = tempfile::tempdir().unwrap();
        let damaged = open_store(dir.path(), "proof", "proof", Write).unwrap();
        damaged.start_call(&start(1, 1, "/work/a")).unwrap();
        damaged.hold_answered(&["held".into()], &[], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch("CREATE TABLE damaged_calls AS SELECT * FROM calls; DROP TABLE calls; ALTER TABLE damaged_calls RENAME TO calls;").unwrap();
        assert_eq!(sql.execute(&format!("UPDATE calls SET {damage} WHERE id=1"), []).unwrap(), 1);
        let mut handles = Vec::new();
        for pid in 2..=21 {
            let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
            call.start_call(&start(pid, i64::from(pid), "/work/b")).unwrap();
            call.hold_answered(&["held".into()], &[], &[]).unwrap();
            assert_eq!(call.unread_calls(), vec![]);
            handles.push(call);
        }
        let count: i64 = sql.query_row("SELECT count(*) FROM calls WHERE started_ms=1", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0, "{label}");
        damaged.unclosed_calls().unwrap();
        assert_eq!(damaged.unread_calls(), vec![]);
    }
}

#[test]
fn damaged_call_counter_is_rebuilt_above_calls_and_holds() {
    for (call_id, hold_name, expected) in [(50, "10", 51), (5, "9", 10)] {
        for damage in ["UPDATE call_ids SET last=X'ff' WHERE slot=0", "UPDATE call_ids SET last='bad' WHERE slot=0", "DELETE FROM call_ids WHERE slot=0"] {
            let dir = tempfile::tempdir().unwrap();
            let existing = open_store(dir.path(), "proof", "proof", Write).unwrap();
            existing.start_call(&start(1, 1, "/work/a")).unwrap();
            existing.hold_answered(&["held".into()], &[], &[]).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute("UPDATE calls SET id=?1 WHERE id=1", [call_id]).unwrap(), 1);
            sql.execute("UPDATE holds SET name=?1 WHERE holder='call' AND name='1'", [hold_name]).unwrap();
            assert_eq!(sql.execute("UPDATE holds SET id='2099-01-01T00:00:00Z' WHERE holder='call' AND name=?1 AND what='written'", [hold_name]).unwrap(), 1);
            assert_eq!(sql.execute(damage, []).unwrap(), 1);
            let next = open_store(dir.path(), "proof", "proof", Write).unwrap();
            next.start_call(&start(2, 2, "/work/b")).unwrap();
            next.hold_answered(&["new".into()], &[], &[]).unwrap();
            let id: i64 = sql.query_row("SELECT id FROM calls WHERE pid=2", [], |row| row.get(0)).unwrap();
            assert_eq!(id, expected, "call={call_id}, hold={hold_name}, {damage}");
        }
    }
}

#[test]
fn unreadable_deferred_receipt_id_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('doomed','','receipt',X'ff',100)", []).unwrap(), 1);
    store.prune_all(&prune()).unwrap();
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::Hold, name: "doomed  receipt".into(), reason: "its id cannot be read".into(),
    }]);
}

#[test]
fn standing_read_names_an_unreadable_doomed_hold_once() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('doomed','','receipt',X'ff',100)", []).unwrap(), 1);
    assert!(store.latest_states("node", "zut").unwrap().is_none());
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::Hold, name: "doomed  receipt".into(), reason: "its id cannot be read".into(),
    }]);
}

#[test]
fn readable_empty_written_hold_name_is_released() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','','written','2000-01-01T00:00:00Z',100)", []).unwrap(), 1);
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','','result','sentinel',101)", []).unwrap(), 1);
    store.prune_all(&prune()).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM holds WHERE holder='call' AND name=''", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
    assert_eq!(store.unread_calls(), vec![]);
}

#[test]
fn unreadable_written_hold_name_does_not_release_the_empty_name() {
    for time in ["'2000-01-01T00:00:00Z'", "X'ff'"] {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','','result','sentinel',100)", []).unwrap(), 1);
        assert_eq!(sql.execute(&format!("INSERT INTO holds (holder,name,what,id,serial) VALUES ('call',X'ff','written',{time},101)"), []).unwrap(), 1);
        store.prune_all(&prune()).unwrap();
        let count: i64 = sql.query_row("SELECT count(*) FROM holds WHERE holder='call' AND name='' AND what='result' AND id='sentinel'", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1, "{time}");
        assert_eq!(store.unread_calls().iter().filter(|u| u.name == "call ? written" && u.reason.contains("its call cannot be read")).count(), 1, "{time}");
    }
}

#[test]
fn close_names_unreadable_written_hold_times() {
    for time in ["NULL", "123"] {
        let dir = tempfile::tempdir().unwrap();
        let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
        call.start_call(&start(1, 1, "/work/a")).unwrap();
        call.hold_answered(&["held".into()], &[], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch("ALTER TABLE holds RENAME TO prior_holds; CREATE TABLE holds (holder, name, what, id, serial); INSERT INTO holds SELECT holder,name,what,id,serial FROM prior_holds; DROP TABLE prior_holds;").unwrap();
        assert_eq!(sql.execute(&format!("UPDATE holds SET id={time} WHERE holder='call' AND name='1' AND what='written'"), []).unwrap(), 1);
        call.close_call(None).unwrap();
        assert_eq!(call.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 1 written".into(), reason: "its time cannot be read".into(),
        }], "{time}");
    }
}

#[test]
fn failing_save_names_unreadable_open_call_times() {
    for time in ["NULL", "123"] {
        let dir = tempfile::tempdir().unwrap();
        let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let result = other.save_run(&run("k", "pass", &[])).unwrap();
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
        let id = other.save_receipt(&receipt).unwrap();
        call.start_call(&start(1, 1, "/work/a")).unwrap();
        call.hold_answered(&[], std::slice::from_ref(&id), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch("ALTER TABLE holds RENAME TO prior_holds; CREATE TABLE holds (holder, name, what, id, serial); INSERT INTO holds SELECT holder,name,what,id,serial FROM prior_holds; DROP TABLE prior_holds;").unwrap();
        assert_eq!(sql.execute(&format!("UPDATE holds SET id={time} WHERE holder='call' AND name='1' AND what='written'"), []).unwrap(), 1);
        other.save_run(&run("k", "fail", &[])).unwrap();
        assert_eq!(other.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 1 written".into(), reason: "its time cannot be read".into(),
        }], "{time}");
        assert_eq!(other.receipt(&id).unwrap(), None, "{time}");
    }
}

macro_rules! damaged_own_holds {
    ($(($case:ident, $sql:literal, $name:literal, $reason:literal)),+ $(,)?) => {$(
        #[test]
        fn $case() {
            let dir = tempfile::tempdir().unwrap();
            let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let other = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let earlier = open_store(dir.path(), "proof", "proof", Write).unwrap();
            earlier.start_call(&start(1, 1, "/work/other")).unwrap();
            earlier.hold_answered(&["held".into()], &[], &[]).unwrap();
            earlier.close_call(None).unwrap();
            call.start_call(&start(2, 2, "/work/a")).unwrap();
            let kept = call.save_run(&run("kept", "pass", &[])).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute($sql, []).unwrap(), 1);
            assert_eq!(call.close_call(None), Ok(()));
            assert_eq!(call.unread_calls(), vec![Unread {
                kind: UnreadKind::Hold, name: $name.into(), reason: $reason.into(),
            }]);
            for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[])).unwrap(); }
            other.prune_all(&live()).unwrap();
            assert_eq!(other.observation_of(&kept).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        }
    )+};
}

damaged_own_holds!(
    (listing_not_json, "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','2','listing','not json',100)", "call 2 listing", "its listing cannot be read"),
    (result_blob, "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','2','result',X'ff',100)", "call 2 result", "its id cannot be read"),
    (what_blob, "INSERT INTO holds (holder,name,what,id,serial) VALUES ('call','2',X'ff','unused',100)", "call 2 ?", "what it holds cannot be read"),
);

#[test]
fn unknown_holder_is_named_and_doomed_holder_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let id = store.save_run(&run("old", "pass", &[])).unwrap();
    for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[])).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('stranger','x','result',?1,100)", [&id]).unwrap(), 1);
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('doomed','','result',?1,101)", [&id]).unwrap(), 1);
    store.prune_all(&live()).unwrap();
    store.prune_all(&live()).unwrap();
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::Hold, name: "stranger x result".into(), reason: "its holder cannot be read".into(),
    }]);
    assert_eq!(store.observation_of(&id).unwrap(), None);
}

#[test]
fn distinct_holds_with_the_same_display_are_each_named_once() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let id = store.save_run(&run("old", "pass", &[])).unwrap();
    for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[])).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES (X'01',X'01','result',?1,100)", [&id]).unwrap(), 1);
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES (X'02',X'02','result',?1,101)", [&id]).unwrap(), 1);
    store.prune_all(&live()).unwrap();
    store.prune_all(&live()).unwrap();
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::Hold, name: "? ? result".into(), reason: "its holder cannot be read".into(),
    }; 2]);
    assert_eq!(store.observation_of(&id).unwrap(), None);
}

macro_rules! damaged_holder_names {
    ($(($case:ident, $sql:literal, $name:literal)),+ $(,)?) => {$(
        #[test]
        fn $case() {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let id = store.save_run(&run("old", "pass", &[])).unwrap();
            for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[])).unwrap(); }
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute($sql, [&id]).unwrap(), 1);
            store.prune_all(&live()).unwrap();
            store.prune_all(&live()).unwrap();
            assert_eq!(store.unread_calls(), vec![Unread {
                kind: UnreadKind::Hold, name: $name.into(), reason: "its holder cannot be read".into(),
            }]);
            assert_eq!(store.observation_of(&id).unwrap(), None);
        }
    )+};
}

damaged_holder_names!(
    (folder_name_blob, "INSERT INTO holds (holder,name,what,id,serial) VALUES ('folder',X'ff','result',?1,100)", "folder ? result"),
    (commit_name_blob, "INSERT INTO holds (holder,name,what,id,serial) VALUES ('commit',X'ff','result',?1,100)", "commit ? result"),
);

#[test]
fn unknown_holder_is_named_only_when_a_holder_is_live() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let id = store.save_run(&run("newest", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("INSERT INTO holds (holder,name,what,id,serial) VALUES ('stranger','x','result',?1,100)", [&id]).unwrap(), 1);
    store.prune_all(&prune()).unwrap();
    assert_eq!(store.unread_calls(), vec![]);
    store.prune_all(&live()).unwrap();
    assert_eq!(store.unread_calls(), vec![Unread {
        kind: UnreadKind::Hold, name: "stranger x result".into(), reason: "its holder cannot be read".into(),
    }]);
}

#[test]
fn clean_stores_name_nothing() {
    both(|store| {
        store.start_call(&start(1, 1, "/work/a")).unwrap();
        store.save_run(&run("clean", "pass", &[])).unwrap();
        store.prune_all(&live()).unwrap();
        assert_eq!(store.close_call(None), Ok(()));
        assert_eq!(store.unread_calls(), vec![]);
    });
}
