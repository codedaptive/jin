mod budgeted;
mod newest_calls;
mod remove_call;
mod close_call_record;
mod open_call_record;
mod unclosed_call_records;
mod check;
mod continuing_proof;
mod decode_states;
mod digest_env;
mod later_steps;
mod not_config_digest;
mod failure;
mod read;
mod read_receipt;
mod read_caller_env;
mod read_config_digest;
mod save_receipt_rows;
mod write_caller_env;
mod refuse_read_only;
mod admit_write;
mod write;
mod write_failure;
#[cfg(test)] mod write_failure_tests;
mod write_guarded;
#[cfg(test)] mod write_guarded_tests;
mod bounded_walk;
mod prune_after_stop;
#[cfg(test)]
mod prune_after_stop_tests;
mod prune_walk;
mod prune_all;
mod prune_held;
#[cfg(test)] mod prune_held_tests;
mod lock_retrying;
#[cfg(test)] mod lock_retrying_tests;
mod prune_lock;
#[cfg(test)] mod prune_lock_tests;
mod positions_hold;
mod store_bytes;
mod vacuum_outcome;
mod walk;
mod write_unbounded;
mod record_holder;
mod live_held;
mod version_set;
mod delete_receipt;
mod held_results;
mod prune;
mod prune_listings;
mod prune_receipts;
mod sweep_sets;
mod build_reads;
mod build_writes;
mod disputed;
mod feedback_id;
mod upsert_findings;
mod history;
mod update_fault_records;
mod inputs;
mod inventories;
mod latest_keys;
mod latest_keys_in;
mod latest_state_row;
mod legacy_rows;
mod legacy_len;
mod legacy_len_of;
mod legacy_len_rows;
mod links;
mod next_position;
mod record;
mod receipts;
mod observation_of;
mod observations;
mod forget_keys;
mod save_runs_forgetting;
mod output_of;
mod paths;
mod predicates;
mod publish;
mod registrations;
mod remove_standing_on;
mod schema;
mod set_cache;
mod repaired;
mod unreadable_sets;
mod upgrade;
mod members_of;
mod usable_sets;
mod deadline;
mod with_deadline;
mod open_store;
mod not_a_store;
mod store_path;

pub use open_store::open_store;
pub use store_path::store_path;

pub struct Database(Db, i32, Deadline, cjin_store::Latch, ccsrv_db::OpenMode);
const VERSION: i32 = 14;
const BUILD_WRITES: i32 = 14;
const BUILD_TIME: i32 = 13;
const ENV_DIGEST: i32 = 11;
const CALLER_ENV: i32 = 10;
const CONFIG_DIGEST: &str = "=config_digest";
const RETENTION: i32 = 9;
const CALLS: i32 = 8;
const RECEIPTS: i32 = 7;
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
