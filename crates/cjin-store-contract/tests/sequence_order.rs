mod support;

use ccsrv_db::OpenMode::Write;
use cjin_store::{History, Observations, Receipt, Receipts, UnreadKind};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::run;

fn receipt(state: &str) -> Receipt {
    Receipt::new(
        "zone:a".into(), "zut".into(), "code".into(),
        [("file".into(), state.into())].into(), Default::default(), vec![], vec![],
    ).unwrap()
}

#[test]
fn damaged_sequence_masks_latest_receipt_and_next_save_uses_the_readable_maximum() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let (a, b, c) = (receipt("a"), receipt("b"), receipt("c"));
    db.save_receipt(&a).unwrap();
    let b_id = db.save_receipt(&b).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipt_states SET sequence=X'ff' WHERE id=?1", [&b_id]).unwrap(), 1);
    assert_eq!(db.latest_receipt("zone:a", "zut").unwrap(), None);
    let unread = db.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut ?");
    assert_eq!(unread[0].reason, "its sequence cannot be read");

    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let c_id = call.save_receipt(&c).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT sequence FROM receipt_states WHERE id=?1", [&c_id], |r| r.get(0)).unwrap(), 2);
    assert_eq!(sql.query_row::<String, _, _>("SELECT typeof(sequence) FROM receipt_states WHERE id=?1", [&b_id], |r| r.get(0)).unwrap(), "blob");
    let unread = call.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut ?");
    assert_eq!(unread[0].reason, "its sequence cannot be read");
}

#[test]
fn damaged_sequence_masks_receipt_for_and_receipt_by_id_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let (a, b) = (receipt("a"), receipt("b"));
    db.save_receipt(&a).unwrap();
    let b_id = db.save_receipt(&b).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipts SET sequence='broken' WHERE id=?1", [&b_id]).unwrap(), 1);
    assert_eq!(db.receipt_for("zone:a", "zut", "code").unwrap(), None);
    let unread = db.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut code");
    assert_eq!(unread[0].reason, "its sequence cannot be read");

    let call = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert_eq!(call.receipt(&b_id).unwrap(), None);
    let unread = call.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut code");
    assert_eq!(unread[0].reason, "its sequence cannot be read");
}

#[test]
fn resaving_the_newest_readable_receipt_does_not_renumber_it() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let (a, b) = (receipt("a"), receipt("b"));
    let b_id = db.save_receipt(&b).unwrap();
    let a_id = db.save_receipt(&a).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipt_states SET sequence=X'ff' WHERE id=?1", [&b_id]).unwrap(), 1);
    assert_eq!(db.save_receipt(&a).unwrap(), a_id);
    assert_eq!(sql.query_row::<(i64, i64), _, _>(
        "SELECT s.sequence, r.sequence FROM receipt_states s JOIN receipts r ON r.id=s.id WHERE s.id=?1",
        [&a_id], |r| Ok((r.get(0)?, r.get(1)?)),
    ).unwrap(), (2, 2));
    assert_eq!(sql.query_row::<Vec<u8>, _, _>("SELECT sequence FROM receipt_states WHERE id=?1", [&b_id], |r| r.get(0)).unwrap(), vec![255]);
    let unread = db.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut ?");
    assert_eq!(unread[0].reason, "its sequence cannot be read");
}

#[test]
fn save_runs_made_with_skips_a_damaged_version_set_id() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_runs_made_with(&[run("first", "pass", &[])], "cargo", "root", &[("rustc".into(), "1".into())], &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TABLE damaged_version_sets (id INTEGER, runner TEXT, tools TEXT, root TEXT, UNIQUE(id));
        INSERT INTO damaged_version_sets SELECT id, runner, tools, root FROM version_sets;
        DROP TABLE version_sets;
        ALTER TABLE damaged_version_sets RENAME TO version_sets;
        INSERT INTO version_sets (id, runner, tools, root) VALUES (X'ff', 'other', '[]', 'other');").unwrap();
    let saved = db.save_runs_made_with(&[run("second", "pass", &[])], "cargo", "root", &[("rustc".into(), "2".into())], &[]);
    assert!(saved.is_ok(), "saving past an unreadable version set should succeed: {saved:?}");
    let ids = saved.unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT versions FROM observations WHERE id=?1", [&ids[0]], |r| r.get(0)).unwrap(), 2);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM version_sets WHERE id=X'ff'", [], |r| r.get(0)).unwrap(), 1);
    let unread = db.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert!(matches!(&unread[0].kind, UnreadKind::StoredRecord { .. }));
    assert_eq!(unread[0].name, "the store's version sets");
    assert_eq!(unread[0].reason, "its id cannot be read");
}
