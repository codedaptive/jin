// codechi:test zit
use ccsrv_db::OpenMode::Write;
use cjin_rows::{Row, ENV, WT};
use cjin_store::{BuildReads, Inventories};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;

#[test]
fn version_ten_set_aside_leaves_no_raw_env_bytes_and_vacuums_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = store_path(dir.path(), "proof");
    let token = "hunter2-raw-vacuum-value-";
    let raw = token.repeat(400);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(ENV, "SECRET_A", raw)];
    db.save_inventory_needing("source", "inventory", &rows, &["a".into()], &[], None).unwrap();
    db.save_build_reads("unit", "artifact", &rows).unwrap();
    drop(db);

    let sql = Connection::open(&path).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
    drop(sql);
    assert!(std::fs::read(&path).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value must be present before the set-aside");

    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    assert!(!std::fs::read(&path).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value remains in the set-aside store file");
    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    let wal = std::path::PathBuf::from(wal);
    if wal.exists() {
        assert!(!std::fs::read(&wal).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value remains in the set-aside WAL");
    }

    let canary = "canary-free-page-bytes-7f3a";
    let sql = Connection::open(&path).unwrap();
    sql.execute_batch("PRAGMA secure_delete=OFF;").unwrap();
    sql.execute("INSERT INTO receipt_caller_env (receipt, name, value) VALUES ('canary-r', 'canary-n', ?1)", [canary]).unwrap();
    sql.execute("DELETE FROM receipt_caller_env WHERE receipt='canary-r' AND name='canary-n'", []).unwrap();
    drop(sql);
    assert!(std::fs::read(&path).unwrap().windows(canary.len()).any(|bytes| bytes == canary.as_bytes()), "canary must be present before the second open");

    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    assert!(std::fs::read(&path).unwrap().windows(canary.len()).any(|bytes| bytes == canary.as_bytes()), "second open must not vacuum away the canary");
}

#[test]
fn a_version_ten_set_aside_keeps_an_undecodable_block_unchanged() {
    let mut failed = Vec::new();
    for case in ["input_blocks.data", "crate_builds.reads"] {
        let dir = tempfile::tempdir().unwrap();
        let path = store_path(dir.path(), "proof");
        let token = "hunter2-undecodable-block-token-";
        let raw = format!("not json {}", token.repeat(400));
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let rows = [Row::new(WT, "file", "hash")];
        db.save_inventory_needing("source", "inventory", &rows, &["a".into()], &[], None).unwrap();
        db.save_build_reads("unit", "artifact", &rows).unwrap();
        drop(db);

        let sql = Connection::open(&path).unwrap();
        match case {
            "input_blocks.data" => sql.execute("INSERT INTO input_blocks (id, data) VALUES (77, ?1)", [&raw]).unwrap(),
            _ => sql.execute("UPDATE crate_builds SET reads=?1 WHERE unit='unit' AND artifact='artifact'", [&raw]).unwrap(),
        };
        sql.execute_batch("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
        drop(sql);
        assert!(std::fs::read(&path).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "{case}: raw token must be present before the set-aside");

        let opened = open_store(dir.path(), "proof", "proof", Write);
        if let Err(error) = &opened {
            failed.push(format!("{case}: writing open must succeed: {error:?}"));
        }
        drop(opened);
        let sql = Connection::open(&path).unwrap();
        let query = match case {
            "input_blocks.data" => "SELECT data FROM input_blocks WHERE id=77",
            _ => "SELECT reads FROM crate_builds WHERE unit='unit' AND artifact='artifact'",
        };
        let actual: rusqlite::Result<String> = sql.query_row(query, [], |row| row.get(0));
        if actual.as_ref().ok() != Some(&raw) {
            failed.push(format!("{case}: expected {raw:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn slot_one_marker_resumes_with_vacuum_and_deletes_the_marker() {
    let dir = tempfile::tempdir().unwrap();
    let path = store_path(dir.path(), "resume");
    drop(open_store(dir.path(), "resume", "resume", Write).unwrap());

    let token = "hunter2-slot-one-resume-value-";
    let raw = token.repeat(400);
    let sql = Connection::open(&path).unwrap();
    sql.execute_batch("PRAGMA secure_delete=OFF; DELETE FROM env_digest_pending; INSERT INTO env_digest_pending (slot) VALUES (1);").unwrap();
    sql.execute("INSERT INTO receipt_caller_env (receipt, name, value) VALUES ('resume-r', 'SECRET_A', ?1)", [&raw]).unwrap();
    sql.execute("DELETE FROM receipt_caller_env WHERE receipt='resume-r'", []).unwrap();
    drop(sql);
    assert!(std::fs::read(&path).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value must sit in free pages before the resume");

    drop(open_store(dir.path(), "resume", "resume", Write).unwrap());
    assert!(!std::fs::read(&path).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value remains in the store file after the slot-1 resume");
    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    let wal = std::path::PathBuf::from(wal);
    if wal.exists() {
        assert!(!std::fs::read(&wal).unwrap().windows(token.len()).any(|bytes| bytes == token.as_bytes()), "raw value remains in the WAL after the slot-1 resume");
    }
    let sql = Connection::open(&path).unwrap();
    let markers: i64 = sql.query_row("SELECT COUNT(*) FROM env_digest_pending", [], |row| row.get(0)).unwrap();
    assert_eq!(markers, 0, "the slot-1 marker must be deleted after VACUUM");
}
