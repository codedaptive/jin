//! Proof records in ccsrv-db.
mod batches;
mod build_reads;
mod history;
mod inventories;
mod observations;
mod paths;
mod predicates;
mod registrations;
mod schema;
/// A connection to the proof store.
pub struct Database(Db);
impl cjin_store::Store for Database {}
use ccsrv_db::persistence_kit::StoragePredicate;
use ccsrv_db::{text_of, Db, OpenMode};
use predicates::{keys, values};
use schema::schema;
use std::path::{Path, PathBuf};

/// The database of repository `repository_id`, opened for writing (created when missing) or read-only (never
/// created). Err is the message for exit 4. A database written before `row_hashes` existed gets it filled from
/// the reverse index on its first writing open.
pub fn open_store(state: &Path, repository_id: &str, mode: OpenMode) -> Result<Database, String> {
    let path = store_path(state, repository_id);
    let db = Db::open(&path, &schema(mode), mode).map_err(|e| e.to_string())?;
    if mode == OpenMode::Write {
        fill_row_hashes(&db)?;
    }
    Ok(Database(db))
}

fn fill_row_hashes(db: &Db) -> Result<(), String> {
    let none: Option<&StoragePredicate> = None;
    let (have, paths) = db
        .read(|store| Ok((store.count("row_hashes", none).map_err(Db::kit)?, store.count("paths", none).map_err(Db::kit)?)))
        .map_err(|e| e.to_string())?;
    if have > 0 || paths == 0 {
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
