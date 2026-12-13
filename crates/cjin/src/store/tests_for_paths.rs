//! The reverse index: tests registered on paths.

use super::predicates::all_eq;
use ccsrv_db::{text_of, Db};
use std::collections::BTreeSet;

/// Every (test, key) registered on worktree path `name` at `hash` (any hash when None), directly or through a group
/// that holds it.
pub fn tests_for_paths(db: &Db, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
    db.read(|store| {
        let mut pairs = vec![("kind", "wt"), ("name", name)];
        if let Some(hash) = hash {
            pairs.push(("hash", hash));
        }
        let rows = store.query("paths", Some(&all_eq("paths", &pairs)), &[], None, None).map_err(Db::kit)?;
        let mut out: BTreeSet<(String, String)> = rows.iter().map(|r| (text_of(r, "test"), text_of(r, "key"))).collect();
        let mut member = vec![("kind", "wt"), ("member", name)];
        if let Some(hash) = hash {
            member.push(("member_hash", hash));
        }
        for group in store.query("groups", Some(&all_eq("groups", &member)), &[], None, None).map_err(Db::kit)? {
            let (gname, ghash) = (text_of(&group, "name"), text_of(&group, "hash"));
            let via = [("kind", "group"), ("name", gname.as_str()), ("hash", ghash.as_str())];
            for r in store.query("paths", Some(&all_eq("paths", &via)), &[], None, None).map_err(Db::kit)? {
                out.insert((text_of(&r, "test"), text_of(&r, "key")));
            }
        }
        Ok(out)
    })
    .map_err(|e| e.to_string())
}
