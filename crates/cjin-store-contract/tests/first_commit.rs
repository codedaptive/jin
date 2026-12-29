// codechi:test zit
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::{FirstCommit, History, OpenError, SetAside, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use store_memory::Memory;

const A: &str = "aaaaaaaaaaaa1111111111111111111111111111";
const B: &str = "bbbbbbbbbbbb2222222222222222222222222222";
const SAME_PREFIX: &str = "aaaaaaaaaaaa2222222222222222222222222222";
const C: &str = "cccccccccccc3333333333333333333333333333";
const SHORT: &str = "aaaaaaaaaaaa";

#[test]
fn creation_records_the_first_commit() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), A, A, Write).unwrap();
    let built = Memory::default().with_first_commit(A);
    let opened = Memory::default().open_as(A, A).unwrap();
    for (name, store) in [("database", &db as &dyn Store), ("builder", &built), ("open", &opened)] {
        assert_eq!(store.first_commit(), Ok(FirstCommit::Id(A.to_string())), "{name}");
    }
}

#[test]
fn unreadable_first_commit_is_not_none_or_adopted() {
    let mut failed = Vec::new();
    for (name, short) in [(SHORT, true), (A, false)] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let original = open_store(dir.path(), name, A, Write).unwrap();
            let path = store_path(dir.path(), name);
            let sql = Connection::open(&path).unwrap();
            assert_eq!(sql.execute("UPDATE store_identity SET first_commit=X'ff' WHERE slot=0", []).unwrap(), 1);
            assert_eq!(original.first_commit(), Ok(FirstCommit::Unreadable("its first commit cannot be read".into())), "{name}");
            drop(original);
            if short {
                assert_eq!(open_store(dir.path(), name, A, Write).err(), Some(OpenError::NotThisRepository {
                    path: path.clone(), recorded: "Jin cannot identify (its first commit cannot be read)".into(), asked: A.into(),
                }), "{name}");
            } else {
                let db = open_store(dir.path(), name, A, Write).unwrap();
                assert_eq!(db.first_commit(), Ok(FirstCommit::Unreadable("its first commit cannot be read".into())), "{name}");
                let lines: Vec<_> = db.unread_calls().iter().map(ToString::to_string).collect();
                assert_eq!(lines.iter().filter(|line| *line == "the store's first commit: a stored record cannot be read (its first commit cannot be read); it is left as it is.").count(), 1, "{name}: {lines:?}");
            }
            let bytes: Vec<u8> = sql.query_row("SELECT first_commit FROM store_identity WHERE slot=0", [], |row| row.get(0)).unwrap();
            assert_eq!(bytes, [0xff], "{name}");
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn matching_short_name_opens_the_recorded_repository() {
    let memory = Memory::default().with_first_commit(A);
    let reopened = memory.open_as(SHORT, A).unwrap();
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let db = open_store(dir.path(), SHORT, A, Write).unwrap();
    for (name, store) in [("memory", &reopened as &dyn Store), ("database", &db)] {
        assert_eq!(store.first_commit(), Ok(FirstCommit::Id(A.to_string())), "{name}");
    }
}

#[test]
fn mismatched_short_name_is_refused_without_changing_the_store() {
    for asked in [B, SAME_PREFIX] {
        let memory = Memory::default().with_first_commit(A);
        let error = match memory.open_as(SHORT, asked) {
            Err(error) => error,
            Ok(_) => panic!("memory accepted {asked}"),
        };
        assert_eq!(error, OpenError::NotThisRepository {
            path: PathBuf::from(SHORT), recorded: A.into(), asked: asked.into(),
        });
        assert_eq!(memory.first_commit(), Ok(FirstCommit::Id(A.to_string())));

        for held in [false, true] {
            for (mode_label, mode) in [("write", Write), ("read-only", ReadOnly)] {
                let label = format!("{mode_label}, {asked}, held-wal={held}");
                let dir = tempfile::tempdir().unwrap();
                drop(open_store(dir.path(), SHORT, A, Write).unwrap());
                let path = store_path(dir.path(), SHORT);
                let writer = held.then(|| hold_wal(&path));
                let before = files_in(dir.path());
                if held {
                    assert!(before.get(Path::new("aaaaaaaaaaaa.db-wal")).is_some_and(|wal| !wal.is_empty()), "{label}: WAL has no records");
                }
                let error = match open_store(dir.path(), SHORT, asked, mode) {
                    Err(error) => error,
                    Ok(db) => {
                        drop(db);
                        panic!("{label} accepted {asked}");
                    }
                };
                assert_eq!(error, OpenError::NotThisRepository {
                    path: path.clone(), recorded: A.into(), asked: asked.into(),
                }, "{label}");
                assert_stored_files_unchanged(&before, &files_in(dir.path()), &label);
                let db = open_store(dir.path(), SHORT, A, ReadOnly).unwrap();
                assert_eq!(db.first_commit(), Ok(FirstCommit::Id(A.to_string())), "{label}");
                drop(db);
                drop(writer);
            }
        }
    }
}

#[test]
fn a_short_name_open_of_a_file_that_is_not_sqlite_is_unreadable_without_changing_it() {
    let mut failed = Vec::new();
    for (label, mode) in [("write", Write), ("read-only", ReadOnly)] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let path = store_path(dir.path(), SHORT);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"not a database, plain text\n").unwrap();
            let before = files_in(dir.path());
            let error = match open_store(dir.path(), SHORT, A, mode) {
                Err(error) => error,
                Ok(_) => panic!("{label} opened a file that is not SQLite"),
            };
            assert_eq!(error, OpenError::Unreadable(format!("{} is not a store Jin can read", path.display())), "{label}");
            assert_stored_files_unchanged(&before, &files_in(dir.path()), label);
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn version_sixteen_probes_identity_before_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    let sql = Connection::open(&path).unwrap();
    drop_serial(&sql);
    sql.execute_batch("UPDATE _storagekit_migrations SET version=16 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build; ALTER TABLE observations DROP COLUMN reason;").unwrap();
    drop(sql);
    let before = std::fs::read(&path).unwrap();
    for mode in [ReadOnly, Write] {
        let error = match open_store(dir.path(), SHORT, B, mode) {
            Err(error) => error,
            Ok(_) => panic!("version sixteen accepted another repository"),
        };
        assert_eq!(error, OpenError::NotThisRepository { path: path.clone(), recorded: A.into(), asked: B.into() });
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!dir.path().join("aaaaaaaaaaaa.2.db").exists());
    }
}

#[test]
fn newer_schema_refuses_another_repository_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    let sql = Connection::open(&path).unwrap();
    assert_eq!(sql.execute("UPDATE _storagekit_migrations SET version=22 WHERE kit_id='ccjin'", []).unwrap(), 1);
    drop(sql);
    let mut failed = Vec::new();
    for (label, mode) in [("write", Write), ("read-only", ReadOnly)] {
        let result = std::panic::catch_unwind(|| {
            let before = files_in(dir.path());
            let error = match open_store(dir.path(), SHORT, B, mode) {
                Err(error) => error,
                Ok(_) => panic!("{label} accepted another repository"),
            };
            assert_stored_files_unchanged(&before, &files_in(dir.path()), label);
            assert_eq!(error, OpenError::NotThisRepository {
                path: path.clone(), recorded: A.into(), asked: B.into(),
            }, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    let error = match open_store(dir.path(), SHORT, A, ReadOnly) {
        Err(error) => error,
        Ok(_) => panic!("read-only accepted a newer schema"),
    };
    assert_eq!(error, OpenError::Newer { path, found: 22, ours: 21 });
    assert!(failed.is_empty(), "mismatched repository cases failed: {failed:?}");
}

#[test]
fn first_write_adopts_an_idless_store() {
    let memory = Memory::default();
    assert_eq!(memory.first_commit(), Ok(FirstCommit::None), "memory before adoption");
    let memory = memory.open_as(SHORT, C).unwrap();
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), SHORT)).unwrap();
    assert_eq!(sql.execute("DELETE FROM store_identity", []).unwrap(), 1);
    drop(sql);
    let db = open_store(dir.path(), SHORT, C, Write).unwrap();
    for (name, store) in [("memory", &memory as &dyn Store), ("database", &db)] {
        assert_eq!(store.first_commit(), Ok(FirstCommit::Id(C.to_string())), "{name}");
    }
}

#[test]
fn read_only_open_does_not_adopt_an_idless_database() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), SHORT)).unwrap();
    assert_eq!(sql.execute("DELETE FROM store_identity", []).unwrap(), 1);
    drop(sql);
    for attempt in ["first", "later"] {
        let db = open_store(dir.path(), SHORT, C, ReadOnly).unwrap();
        assert_eq!(db.first_commit(), Ok(FirstCommit::None), "{attempt}");
    }
}

#[test]
fn full_id_name_does_not_check_or_replace_a_recorded_id() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), A, A, Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), A)).unwrap();
    assert_eq!(sql.execute("UPDATE store_identity SET first_commit=?1 WHERE slot=0", [B]).unwrap(), 1);
    drop(sql);
    let db = open_store(dir.path(), A, A, Write).unwrap();
    assert_eq!(db.first_commit(), Ok(FirstCommit::Id(B.to_string())));
    drop(db);
    let db = open_store(dir.path(), A, A, ReadOnly).unwrap();
    assert_eq!(db.first_commit(), Ok(FirstCommit::Id(B.to_string())));
}

#[test]
fn version_fifteen_without_identity_is_set_aside_and_new_store_adopts() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, A, Write).unwrap());
    let old = store_path(dir.path(), SHORT);
    let new = dir.path().join("aaaaaaaaaaaa.2.db");
    let sql = Connection::open(&old).unwrap();
    drop_serial(&sql);
    sql.execute_batch("DROP TABLE store_identity; UPDATE _storagekit_migrations SET version=15 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build; ALTER TABLE observations DROP COLUMN reason;").unwrap();
    drop(sql);
    let before = std::fs::read(&old).unwrap();
    assert!(matches!(open_store(dir.path(), SHORT, A, ReadOnly), Err(OpenError::Missing(path)) if path == new));
    let db = open_store(dir.path(), SHORT, A, Write).unwrap();
    assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
    assert_eq!(db.first_commit(), Ok(FirstCommit::Id(A.to_string())));
    drop(db);
    assert_eq!(std::fs::read(&old).unwrap(), before);
    let sql = Connection::open(&new).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap();
    assert_eq!(version, 21);
}

fn drop_serial(sql: &Connection) {
    for table in ["observations", "outputs", "holds"] {
        sql.execute_batch(&format!("DROP INDEX IF EXISTS {table}_serial;")).unwrap();
        let count: i64 = sql.query_row(&format!("SELECT count(*) FROM pragma_table_info('{table}') WHERE name='serial'"), [], |row| row.get(0)).unwrap();
        if count != 0 {
            sql.execute_batch(&format!("ALTER TABLE {table} DROP COLUMN serial;")).unwrap();
        }
    }
}

fn files_in(state: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    std::fs::read_dir(state).unwrap().map(|entry| {
        let path = entry.unwrap().path();
        (path.file_name().unwrap().into(), std::fs::read(&path).unwrap())
    }).collect()
}

fn assert_stored_files_unchanged(before: &BTreeMap<PathBuf, Vec<u8>>, after: &BTreeMap<PathBuf, Vec<u8>>, label: &str) {
    for (name, bytes) in before {
        if !name.to_string_lossy().ends_with("-shm") {
            assert_eq!(after.get(name), Some(bytes), "{label}: {} changed or disappeared", name.display());
        }
    }
    for (name, bytes) in after {
        if !before.contains_key(name) {
            let name_text = name.to_string_lossy();
            assert!(name_text.ends_with("-shm") || (name_text.ends_with("-wal") && bytes.is_empty()),
                "{label}: unexpected new file or nonempty WAL {}", name.display());
        }
    }
}

fn hold_wal(path: &Path) -> Connection {
    let connection = Connection::open(path).unwrap();
    connection.execute_batch("PRAGMA wal_autocheckpoint=0; CREATE TABLE held_wal(x); INSERT INTO held_wal VALUES (1);").unwrap();
    connection
}

#[test]
fn mismatched_short_name_is_refused_for_set_aside_without_changing_any_file() {
    for held in [false, true] {
        for (mode_label, mode) in [("write", Write), ("read-only", ReadOnly)] {
            let label = format!("{mode_label}, {B}, held-wal={held}");
            let dir = tempfile::tempdir().unwrap();
            let old = store_path(dir.path(), SHORT);
            let new = dir.path().join("aaaaaaaaaaaa.2.db");
            drop(open_store(dir.path(), SHORT, A, Write).unwrap());
            let sql = Connection::open(&old).unwrap();
            drop_serial(&sql);
            sql.execute_batch("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'; DROP TABLE store_identity; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
            drop(sql);
            let db = open_store(dir.path(), SHORT, A, Write).unwrap();
            assert_eq!(db.first_commit(), Ok(FirstCommit::Id(A.to_string())));
            drop(db);
            assert!(new.exists(), "{label}");
            std::fs::remove_file(dir.path().join("aaaaaaaaaaaa.set-aside-lock")).unwrap();
            let writer = held.then(|| hold_wal(&new));
            let before = files_in(dir.path());
            if held {
                assert!(before.get(Path::new("aaaaaaaaaaaa.2.db-wal")).is_some_and(|wal| !wal.is_empty()), "{label}: WAL has no records");
            }
            let error = match open_store(dir.path(), SHORT, B, mode) {
                Err(error) => error,
                Ok(_) => panic!("{label} accepted {B}"),
            };
            assert_eq!(error, OpenError::NotThisRepository {
                path: new, recorded: A.into(), asked: B.into(),
            }, "{label}");
            assert_stored_files_unchanged(&before, &files_in(dir.path()), &label);
            assert!(!dir.path().join("aaaaaaaaaaaa.set-aside-lock").exists(), "{label}");
            drop(writer);
        }
    }
}
