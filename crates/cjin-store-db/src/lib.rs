mod budgeted;
mod check;
mod decode_states;
mod failure;
mod read;
mod read_receipt;
mod write;
mod catch_up;
mod delete_receipt;
mod held_results;
mod prune;
mod prune_receipts;
mod sweep_sets;
mod build_reads;
mod disputed;
mod history;
mod inputs;
mod inventories;
mod links;
mod next_position;
mod record;
mod receipts;
mod observations;
mod paths;
mod predicates;
mod publish;
mod registrations;
mod remove_standing_on;
mod schema;
mod set_cache;
mod upgrade;
mod deadline;
mod with_deadline;
mod open_store;
mod store_path;

pub use open_store::open_store;
pub use store_path::store_path;

pub struct Database(Db, i32, Deadline, std::sync::OnceLock<cjin_store::Unusable>);
/// The schema version this build writes.
const VERSION: i32 = 7;
/// The schema version from which receipts are read: an older database's receipts answer for nothing, and its first
/// writing open drops them and keeps its results (ruling 41), in the same transaction as the step to this version.
const RECEIPTS: i32 = 7;
/// The schema version from which inputs are indexed by row and by set member; a reader of an older database sees only
/// the old per-row tables.
const INDEXED: i32 = 5;
impl cjin_store::Store for Database {}
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::{Deadline, OpenError};
use predicates::{keys, values};

fn open_error(error: DbError) -> OpenError {
    match error {
        DbError::Missing(path) => OpenError::Missing(path),
        DbError::Newer { path, found, ours } => OpenError::Newer { path, found, ours },
        DbError::Older { path, found, ours } => OpenError::Older { path, found, ours },
        DbError::NotLocal { path, file_system } => OpenError::NotLocal { path, file_system },
        DbError::Busy(why) => OpenError::Busy(why),
        DbError::Backend(why) => OpenError::Unreadable(why),
    }
}

fn fill_row_hashes(db: &Db) -> Result<(), DbError> {
    let needs_index = db.read(|store| {
        let empty = |table| store.query(table, None, &[], Some(1), None).map(|r| r.is_empty()).map_err(Db::kit);
        Ok(empty("row_hashes")? && !empty("paths")?)
    })?;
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
