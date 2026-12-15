//! Proof records in ccsrv-db.
mod build_reads;
mod history;
mod inputs;
mod inventories;
mod links;
mod record;
mod receipts;
mod observations;
mod paths;
mod predicates;
mod registrations;
mod schema;
mod upgrade;
/// A connection to the proof store and the schema version it was opened at.
pub struct Database(Db, i32);
/// The schema version this build writes.
const VERSION: i32 = 6;
/// The schema version from which receipts are read: an older database's receipts answer for nothing, and its first
/// writing open drops them and keeps its results (ruling 41).
const RECEIPTS: i32 = 6;
/// The schema version from which inputs are indexed by row and by set member; a reader of an older database sees only
/// the old per-row tables.
const INDEXED: i32 = 5;
impl cjin_store::Store for Database {}
use ccsrv_db::{text_of, Db, OpenMode};
use predicates::{keys, values};
use schema::schema;
use std::path::{Path, PathBuf};

/// The database of repository `repository_id`, opened for writing (created when missing) or read-only (never
/// created). Err is the message for exit 4. A database written before `row_hashes` existed gets it filled from
/// the reverse index on its first writing open; one written before inputs were indexed gets its dictionary and sets
/// indexed on its first writing open; one of an older schema has its receipts dropped on its first writing open.
pub fn open_store(state: &Path, repository_id: &str, mode: OpenMode) -> Result<Database, String> {
    let path = store_path(state, repository_id);
    let older = mode == OpenMode::Write && path.is_file()
        && matches!(Db::open(&path, &schema(OpenMode::ReadOnly, VERSION), OpenMode::ReadOnly), Err(ccsrv_db::DbError::Older { .. }));
    let (db, version) = match Db::open(&path, &schema(mode, VERSION), mode) {
        Err(ccsrv_db::DbError::Older { found: version @ 1..VERSION, .. }) if mode == OpenMode::ReadOnly => {
            (Db::open(&path, &schema(mode, version), mode).map_err(|e| e.to_string())?, version)
        }
        result => (result.map_err(|e| e.to_string())?, VERSION),
    };
    if mode == OpenMode::Write {
        fill_row_hashes(&db)?;
        upgrade::index_inputs(&db)?;
        if older {
            upgrade::drop_receipts(&db)?;
        }
    }
    Ok(Database(db, version))
}

fn fill_row_hashes(db: &Db) -> Result<(), String> {
    let needs_index = db.read(|store| {
        let empty = |table| store.query(table, None, &[], Some(1), None).map(|r| r.is_empty()).map_err(Db::kit);
        Ok(empty("row_hashes")? && !empty("paths")?)
    }).map_err(|e| e.to_string())?;
    if !needs_index {
        return Ok(());
    }
    db.write(|store| {
        for row in store.query("paths", None, &[], None, None).map_err(Db::kit)? {
            let (kind, name, hash) = (text_of(&row, "kind"), text_of(&row, "name"), text_of(&row, "hash"));
            let distinct = [("kind", kind.as_str()), ("name", name.as_str()), ("hash", hash.as_str())];
            store.upsert("row_hashes", values(&distinct, &[]), &keys(&["kind", "name", "hash"])).map_err(Db::kit)?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// The repository database in the caller's state folder.
pub fn store_path(state: &Path, repository_id: &str) -> PathBuf {
    state.join(format!("{repository_id}.db"))
}

/// Encode a snapshot without tying the row interface to a storage format.
fn encode_rows(rows: &[cjin_rows::Row]) -> Result<String, String> {
    let fields: Vec<_> = rows.iter().map(|r| [&r.kind, &r.name, &r.hash]).collect();
    serde_json::to_string(&fields).map_err(|e| e.to_string())
}

/// Read a complete snapshot or report the malformed record.
fn decode_rows(text: &str) -> Result<Vec<cjin_rows::Row>, String> {
    let rows: Vec<[String; 3]> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(|[kind, name, hash]| cjin_rows::Row { kind, name, hash }).collect())
}
