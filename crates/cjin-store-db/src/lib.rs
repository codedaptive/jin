//! Proof records in ccsrv-db.
mod batches;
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
use std::path::PathBuf;

/// The database of repository `repository_id`, opened for writing (created when missing) or read-only (never
/// created). Err is the message for exit 4. A database written before `row_hashes` existed gets it filled from
/// the reverse index on its first writing open.
pub fn open_store(repository_id: &str, mode: OpenMode) -> Result<Database, String> {
    let path = store_path(repository_id)?;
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

/// `<state>/ccjin/<repository id>.db`, outside every worktree: `<state>` is `CJIN_STATE_DIR` when set, else
/// `$XDG_STATE_HOME`, else `~/.local/state` (`%LOCALAPPDATA%` on Windows).
pub fn store_path(repository_id: &str) -> Result<PathBuf, String> {
    let file = format!("{repository_id}.db");
    if let Some(dir) = std::env::var_os("CJIN_STATE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir).join(file));
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    };
    base.map(|b| b.join("ccjin").join(file)).ok_or_else(|| "No home folder for the database; set CJIN_STATE_DIR.".into())
}
