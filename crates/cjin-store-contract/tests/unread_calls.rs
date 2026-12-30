// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{History, Inventories, Live, Observations, Prune, Receipts, Store, StoredOutcome, Unread, UnreadKind};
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
    let prior = earlier.save_run(&run("prior", "pass", &[]), &[]).unwrap();
    earlier.close_call(None).unwrap();
    call.start_call(&start(2, 2, "/work/a")).unwrap();
    let held = call.save_run(&run("held", "pass", &[]), &[]).unwrap();
    for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
                call.save_run(&run("later", "pass", &[]), &[]).unwrap();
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
    call.save_run(&run("held", "pass", &[]), &[]).unwrap();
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
    call.save_run(&run("held", "pass", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TABLE damaged_calls AS SELECT * FROM calls; DROP TABLE calls; ALTER TABLE damaged_calls RENAME TO calls;").unwrap();
    assert_eq!(sql.execute("UPDATE calls SET id='not-an-id' WHERE id=1", []).unwrap(), 1);
    call.unclosed_calls().unwrap();
    call.unclosed_calls().unwrap();
    call.save_run(&run("later", "pass", &[]), &[]).unwrap();
    call.prune_all(&live()).unwrap();
    assert_eq!(call.close_call(None), Ok(()));
    assert_eq!(call.unread_calls(), vec![]);
}

#[test]
fn damaged_written_hold_is_named_on_the_call_handle_and_gone_after_the_call_ages_out() {
    damaged_case("UPDATE holds SET id=X'ff' WHERE holder='call' AND name='2' AND what='written'", |call, other, prior, held| {
        let later = call.save_run(&run("later", "pass", &[]), &[]).unwrap();
        assert_eq!(other.observation_of(&later).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        assert_eq!(call.unread_calls(), vec![Unread {
            kind: UnreadKind::Hold, name: "call 2 written".into(), reason: "its time cannot be read".into(),
        }]);
        for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
        let later = call.save_run(&run("later", "pass", &[]), &[]).unwrap();
        assert_eq!(other.observation_of(&later).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        for key in ["new3", "new4"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
fn trimming_spares_a_newer_call_sharing_a_damaged_id() {
    for (label, id) in [("text", "'shared'"), ("blob", "X'ff'"), ("null", "NULL")] {
        let dir = tempfile::tempdir().unwrap();
        let damaged = open_store(dir.path(), "proof", "proof", Write).unwrap();
        damaged.start_call(&start(1, 1, "/work/a")).unwrap();
        damaged.hold_answered(&["held".into()], &[], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch("CREATE TABLE damaged_calls AS SELECT * FROM calls; DROP TABLE calls; ALTER TABLE damaged_calls RENAME TO calls;").unwrap();
        let mut handles = Vec::new();
        for pid in 2..=21 {
            if pid == 21 {
                assert_eq!(sql.execute(&format!("UPDATE calls SET id={id} WHERE started_ms IN (1, 20)"), []).unwrap(), 2, "{label}");
            }
            let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
            call.start_call(&start(pid, i64::from(pid), "/work/b")).unwrap();
            call.hold_answered(&["held".into()], &[], &[]).unwrap();
            handles.push(call);
        }
        let started: Vec<i64> = sql.prepare("SELECT started_ms FROM calls WHERE started_ms IN (1, 20)").unwrap()
            .query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(started, [20], "{label}");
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
        let result = other.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
            vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![]).unwrap();
        let id = other.save_receipt(&receipt).unwrap();
        call.start_call(&start(1, 1, "/work/a")).unwrap();
        call.hold_answered(&[], std::slice::from_ref(&id), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch("ALTER TABLE holds RENAME TO prior_holds; CREATE TABLE holds (holder, name, what, id, serial); INSERT INTO holds SELECT holder,name,what,id,serial FROM prior_holds; DROP TABLE prior_holds;").unwrap();
        assert_eq!(sql.execute(&format!("UPDATE holds SET id={time} WHERE holder='call' AND name='1' AND what='written'"), []).unwrap(), 1);
        other.save_run(&run("k", "fail", &[]), &[]).unwrap();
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
            let kept = call.save_run(&run("kept", "pass", &[]), &[]).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute($sql, []).unwrap(), 1);
            assert_eq!(call.close_call(None), Ok(()));
            assert_eq!(call.unread_calls(), vec![Unread {
                kind: UnreadKind::Hold, name: $name.into(), reason: $reason.into(),
            }]);
            for key in ["new1", "new2"] { other.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
    let id = store.save_run(&run("old", "pass", &[]), &[]).unwrap();
    for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
    let id = store.save_run(&run("old", "pass", &[]), &[]).unwrap();
    for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
            let id = store.save_run(&run("old", "pass", &[]), &[]).unwrap();
            for key in ["new1", "new2"] { store.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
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
    let id = store.save_run(&run("newest", "pass", &[]), &[]).unwrap();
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
        store.save_run(&run("clean", "pass", &[]), &[]).unwrap();
        store.prune_all(&live()).unwrap();
        assert_eq!(store.close_call(None), Ok(()));
        assert_eq!(store.unread_calls(), vec![]);
    });
}

#[test]
fn a_save_meeting_a_damaged_input_row_names_it_once() {
    use cjin_rows::{Row, WT};

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("old", "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET hash = X'00' WHERE name = 'f'", []).unwrap(), 1);
    drop(sql);
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    for key in ["new", "newer"] {
        call.save_run(&run(key, "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();
    }
    assert_eq!(call.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "a".into(), reason: "its hash cannot be read".into(),
    }]);
}

#[test]
fn a_damaged_input_row_is_named_only_for_the_tests_whose_old_sets_list_it() {
    use cjin_rows::{Row, WT};

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let x = [Row::new(WT, "f", "f")];
    let y = [Row::new(WT, "f", "g")];
    db.save_runs(&[
        cjin_store::SavedRun { test: "x", ..run("k1", "pass", &x) },
        cjin_store::SavedRun { test: "y", ..run("k1", "pass", &y) },
    ], &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET hash=X'00' WHERE name='f' AND hash='f'", []).unwrap(), 1);
    db.save_runs(&[
        cjin_store::SavedRun { test: "y", ..run("k2", "pass", &y) },
        cjin_store::SavedRun { test: "x", ..run("k2", "pass", &x) },
    ], &[]).unwrap();
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "x".into(), reason: "its hash cannot be read".into(),
    }]);
}

#[test]
fn a_damaged_row_listed_by_two_tests_is_named_once_under_the_first_saved() {
    use cjin_rows::{Row, WT};

    let mut failed = Vec::new();
    for (first, second) in [("x", "y"), ("y", "x")] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let rows = [Row::new(WT, "f", "f")];
        db.save_runs(&[
            cjin_store::SavedRun { test: "x", ..run("k1", "pass", &rows) },
            cjin_store::SavedRun { test: "y", ..run("k1", "pass", &rows) },
        ], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let count: i64 = sql.query_row("SELECT count(*) FROM input_rows WHERE name='f'", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1, "{first} then {second}");
        assert_eq!(sql.execute("UPDATE input_rows SET hash=X'00' WHERE name='f'", []).unwrap(), 1);
        let saved = db.save_runs(&[
            cjin_store::SavedRun { test: first, ..run("k2", "pass", &rows) },
            cjin_store::SavedRun { test: second, ..run("k2", "pass", &rows) },
        ], &[]);
        let actual = db.unread_calls();
        let expected = vec![Unread { kind: UnreadKind::InputRecord, name: first.into(), reason: "its hash cannot be read".into() }];
        if saved.is_err() || actual != expected {
            failed.push(format!("{first} then {second}: save={saved:?}, unread={actual:?}, expected={expected:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn a_saving_owners_unreadable_old_set_or_link_is_named_for_it() {
    use cjin_rows::{Row, WT};

    let mut failed = Vec::new();
    for (case, statements, reason) in [
        ("damaged row and unreadable members", &[
            "UPDATE input_rows SET hash=X'00' WHERE name='f' AND hash='f'",
            "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner='x' AND key='k1')",
        ][..], "its members cannot be read"),
        ("unreadable members, no damaged row", &[
            "UPDATE input_sets SET members='not json' WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner='x' AND key='k1')",
        ][..], "its members cannot be read"),
        ("missing set row", &[
            "DELETE FROM input_sets WHERE digest=(SELECT digest FROM input_links WHERE scope='test' AND owner='x' AND key='k1')",
        ][..], "its members cannot be read"),
        ("unreadable old link digest", &[
            "UPDATE input_links SET digest=X'00' WHERE scope='test' AND owner='x' AND key='k1'",
        ][..], "its digest cannot be read"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let rows = [Row::new(WT, "f", "f")];
        db.save_run(&cjin_store::SavedRun { test: "x", ..run("k1", "pass", &rows) }, &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for statement in statements {
            assert_eq!(sql.execute(statement, []).unwrap(), 1, "{case}: {statement}");
        }
        let saved = db.save_run(&cjin_store::SavedRun { test: "x", ..run("k2", "pass", &rows) }, &[]);
        let actual = db.unread_calls();
        let expected = vec![Unread { kind: UnreadKind::InputRecord, name: "x".into(), reason: reason.into() }];
        if saved.is_err() || actual != expected {
            failed.push(format!("{case}: save={saved:?}, unread={actual:?}, expected={expected:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn a_save_names_the_test_whose_old_set_lists_a_missing_or_damaged_row() {
    use cjin_rows::{Row, WT};

    let mut failed = Vec::new();
    for (case, first, statements, second, expected) in [
        (
            "listed row deleted",
            vec![Row::new(WT, "f", "f")],
            vec!["DELETE FROM input_rows WHERE name='f'"],
            vec![Row::new(WT, "f", "f")],
            vec![Unread { kind: UnreadKind::InputRecord, name: "x".into(), reason: "its members cannot be read".into() }],
        ),
        (
            "one of two listed rows deleted, table total equals the listed count",
            vec![Row::new(WT, "f", "f"), Row::new(WT, "g", "g")],
            vec![
                "DELETE FROM input_rows WHERE name='f'",
                "INSERT INTO input_rows(position, kind, name, hash) VALUES (99, 'wt', 'o', X'00')",
            ],
            vec![Row::new(WT, "g", "g")],
            vec![Unread { kind: UnreadKind::InputRecord, name: "x".into(), reason: "its members cannot be read".into() }],
        ),
        (
            "damaged row this save does not want",
            vec![Row::new(WT, "f", "f")],
            vec!["UPDATE input_rows SET hash=X'00' WHERE name='f'"],
            vec![Row::new(WT, "g", "g")],
            vec![Unread { kind: UnreadKind::InputRecord, name: "x".into(), reason: "its hash cannot be read".into() }],
        ),
        (
            "damaged orphan row no set lists",
            vec![Row::new(WT, "f", "f")],
            vec!["INSERT INTO input_rows(position, kind, name, hash) VALUES (99, 'wt', 'o', X'00')"],
            vec![Row::new(WT, "f", "f")],
            vec![],
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        db.save_run(&cjin_store::SavedRun { test: "x", ..run("k1", "pass", &first) }, &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for statement in statements {
            assert_eq!(sql.execute(statement, []).unwrap(), 1, "{case}: {statement}");
        }
        let saved = db.save_run(&cjin_store::SavedRun { test: "x", ..run("k2", "pass", &second) }, &[]);
        let actual = db.unread_calls();
        if saved.is_err() || actual != expected {
            failed.push(format!("{case}: save={saved:?}, unread={actual:?}, expected={expected:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn old_startup_is_named_once_per_test_across_repeated_reads() {
    use cjin_rows::{Row, GROUP, WT};
    use cjin_store::RegistrationIndex;

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let old = [Row::new(GROUP, "py:startup", "v")];
    let readable = [Row::new(GROUP, "startup:py", "v")];
    let members = [Row::new(WT, "conftest.py", "h")];
    db.save_runs(&[
        cjin_store::SavedRun { test: "py:first", ..run("k", "pass", &old) },
        cjin_store::SavedRun { test: "py:second", ..run("k", "pass", &old) },
        cjin_store::SavedRun { test: "py:control", group: Some(("startup:py", "v", &members)), ..run("k", "pass", &readable) },
    ], &[]).unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    for _ in 0..2 {
        db.registrations_of(&["py:control".into()]).unwrap();
        assert_eq!(db.rows_of("py:control", "k").unwrap(), readable);
    }
    assert_eq!(db.unread_calls(), vec![]);
    let unread = Unread {
        kind: UnreadKind::InputRecord,
        name: "the startup inputs of py".into(),
        reason: "stored under an older key".into(),
    };
    for (test, count) in [("py:first", 1), ("py:second", 2)] {
        for _ in 0..2 {
            db.registrations_of(&[test.into()]).unwrap();
            db.rows_of(test, "k").unwrap();
        }
        assert_eq!(db.unread_calls(), vec![unread.clone(); count], "{test}");
    }
}

#[test]
fn old_startup_in_legacy_registrations_is_named_once_per_test_by_each_read() {
    use cjin_rows::{Row, GROUP};
    use cjin_store::RegistrationIndex;

    for (owner, expected) in [("py:startup", "the startup inputs of py"), ("py:other:startup", "the startup inputs of py:other")] {
        for operation in ["rows_of", "registrations_of"] {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            for test in ["py:first", "py:second"] {
                db.save_run(&cjin_store::SavedRun { test, ..run("k", "pass", &[Row::new(GROUP, owner, "v")]) }, &[]).unwrap();
            }
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute("DELETE FROM input_links WHERE scope='test'", []).unwrap(), 2);
            for test in ["py:first", "py:second"] {
                assert_eq!(sql.execute("INSERT INTO registration_rows VALUES (?1, 'k', 'group', ?2, 'v')", [test, owner]).unwrap(), 1);
            }
            drop(sql);
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let unread = Unread { kind: UnreadKind::InputRecord, name: expected.into(), reason: "stored under an older key".into() };
            for (test, count) in [("py:first", 1), ("py:second", 2)] {
                for _ in 0..2 {
                    match operation {
                        "rows_of" => { db.rows_of(test, "k").unwrap(); }
                        _ => { db.registrations_of(&[test.into()]).unwrap(); }
                    }
                }
                assert_eq!(db.unread_calls(), vec![unread.clone(); count], "{owner} {operation} {test}");
            }
        }
    }
}

#[test]
fn a_group_link_is_named_by_its_owner() {
    use cjin_rows::{Row, GROUP, WT};

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let members = [Row::new(WT, "f", "f")];
    let old = [Row::new(GROUP, "build:cargo:a", "v1")];
    db.save_run(&cjin_store::SavedRun { group: Some(("build:cargo:a", "v1", &members)), ..run("k1", "pass", &old) }, &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET hash=X'00' WHERE name='f' AND hash='f'", []).unwrap(), 1);
    let new = [Row::new(WT, "f", "f"), Row::new(GROUP, "build:cargo:a", "v2")];
    db.save_run(&cjin_store::SavedRun { group: Some(("build:cargo:a", "v2", &members)), ..run("k2", "pass", &new) }, &[]).unwrap();
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "the cargo build inputs of a".into(), reason: "its hash cannot be read".into(),
    }]);
}

#[test]
fn a_listing_link_is_named_by_its_owner() {
    use cjin_rows::{Row, WT};

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "f", "f")];
    db.save_inventory_needing("py:a", "l1", &rows, &[], &[], None, &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET hash=X'00' WHERE name='f' AND hash='f'", []).unwrap(), 1);
    db.save_inventory_needing("py:a", "l2", &rows, &[], &[], None, &[]).unwrap();
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "the py listing of a".into(), reason: "its hash cannot be read".into(),
    }]);
}

#[test]
fn the_result_saved_past_a_damaged_input_row_holds() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Newest, RegistrationIndex};
    use std::collections::HashMap;

    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("old", "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET position = -1 WHERE name = 'f'", []).unwrap(), 1);
    drop(sql);
    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    call.save_run(&run("new", "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();
    drop(call);
    let db = open_store(dir.path(), "proof", "proof", ccsrv_db::OpenMode::ReadOnly).unwrap();
    assert_eq!(db.latest_keys(&["a".into()]).unwrap(), HashMap::from([("a".into(), Newest::Usable("new".into()))]));
    assert_eq!(db.unread_calls(), vec![]);
}

#[test]
fn damaged_receipts_are_missing_and_named_once() {
    let mut failed = Vec::new();
    for (case, statements, name, reason, scope_changed, state_id) in [
        ("tests json", &["UPDATE receipts SET tests='not json'"][..], "zone:a zut c1", "its tests cannot be parsed", false, false),
        ("tests blob", &["UPDATE receipts SET tests=X'ff'"][..], "zone:a zut c1", "its tests cannot be read", false, false),
        ("children null", &["CREATE TABLE damaged AS SELECT * FROM receipts; DROP TABLE receipts; ALTER TABLE damaged RENAME TO receipts;", "UPDATE receipts SET children=NULL"][..], "zone:a zut c1", "it has no children", false, false),
        ("node blob", &["UPDATE receipts SET node=X'ff'"][..], "? zut c1", "its node cannot be read", true, false),
        ("states row absent", &["DELETE FROM receipt_states"][..], "zone:a zut c1", "it has no file states", false, false),
        ("complete seven", &["UPDATE receipt_states SET complete=7"][..], "zone:a zut c1", "its complete flag cannot be read", false, false),
        ("complete blob", &["UPDATE receipt_states SET complete=X'ff'"][..], "zone:a zut c1", "its complete flag cannot be read", false, false),
        ("files json", &["UPDATE receipt_states SET files='['"][..], "zone:a zut c1", "its files cannot be parsed", false, false),
        ("outside null", &["CREATE TABLE damaged AS SELECT * FROM receipt_states; DROP TABLE receipt_states; ALTER TABLE damaged RENAME TO receipt_states;", "UPDATE receipt_states SET outside=NULL"][..], "zone:a zut c1", "it has no outside hashes", false, false),
        ("files and tests json", &["UPDATE receipts SET tests='not json'", "UPDATE receipt_states SET files='['"][..], "zone:a zut c1", "its files cannot be parsed; its tests cannot be parsed", false, false),
        ("state id blob", &["UPDATE receipt_states SET id=X'ff'"][..], "zone:a zut ?", "its id cannot be read", false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let result = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
            let receipt = Receipt::new(
                "zone:a".into(), "zut".into(), "c1".into(), [("f".into(), "h".into())].into(),
                Default::default(), vec![HeldTest { test: "a".into(), result, outcome: "pass".into() }], vec![],
            ).unwrap();
            let id = db.save_receipt(&receipt).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            for statement in statements { sql.execute_batch(statement).unwrap(); }
            drop(sql);
            let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
            if !state_id {
                assert_eq!(call.receipt(&id).unwrap(), None, "{case}: receipt");
                if !scope_changed { assert_eq!(call.receipt_for("zone:a", "zut", "c1").unwrap(), None, "{case}: receipt_for"); }
            }
            assert_eq!(call.latest_receipt("zone:a", "zut").unwrap(), None, "{case}: latest_receipt");
            if !state_id { assert_eq!(call.latest_states("zone:a", "zut").unwrap(), None, "{case}: latest_states"); }
            let unread = call.unread_calls();
            assert_eq!(unread.len(), 1, "{case}: {unread:?}");
            assert_eq!(unread[0].name, name, "{case}");
            assert_eq!(unread[0].reason, reason, "{case}");
            assert_eq!(unread[0].to_string(), format!("{name}: a receipt Jin cannot read ({reason}); it is missing"), "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn prune_names_a_damaged_receipt_once_for_two_tests() {
    let mut failed = Vec::new();
    for (case, damage, name, reason) in [
        ("tests json", "UPDATE receipts SET tests='not json'", "zone:a zut c1", "its tests cannot be parsed"),
        ("node blob", "UPDATE receipts SET node=X'ff'", "? zut c1", "its node cannot be read"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let mut held = Vec::new();
            for test in ["t1", "t2"] {
                let result = db.save_run(&cjin_store::SavedRun { test, ..run("k", "pass", &[]) }, &[]).unwrap();
                held.push(HeldTest { test: test.into(), result, outcome: "pass".into() });
            }
            db.save_receipt(&Receipt::new("zone:a".into(), "zut".into(), "c1".into(), Default::default(), Default::default(), held, vec![]).unwrap()).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute(damage, []).unwrap(), 1, "{case}");
            drop(sql);
            let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
            call.prune_all(&prune()).unwrap();
            let unread = call.unread_calls();
            assert_eq!(unread.len(), 1, "{case}: {unread:?}");
            assert_eq!(unread[0].name, name, "{case}");
            assert_eq!(unread[0].reason, reason, "{case}");
            assert_eq!(unread[0].to_string(), format!("{name}: a receipt Jin cannot read ({reason}); it is missing"), "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
