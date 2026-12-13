//! The reverse index: tests registered on paths.

use super::predicates::all_eq;
use ccsrv_db::{text_of, Db};
use std::collections::BTreeSet;

/// Every (test, key) registered on worktree path `name` at `hash` (any hash when None).
pub fn tests_for_paths(db: &Db, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
    db.read(|store| {
        let mut pairs = vec![("kind", "wt"), ("name", name)];
        if let Some(hash) = hash {
            pairs.push(("hash", hash));
        }
        let rows = store.query("paths", Some(&all_eq("paths", &pairs)), &[], None, None).map_err(Db::kit)?;
        Ok(rows.iter().map(|r| (text_of(r, "test"), text_of(r, "key"))).collect())
    })
    .map_err(|e| e.to_string())
}
