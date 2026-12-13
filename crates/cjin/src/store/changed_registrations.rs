//! The diff and the lookup (spec 6.2): which registrations a change touches.

use super::predicates::all_eq;
use crate::rows::{Evaluator, Row};
use ccsrv_db::{text_of, Db};
use std::collections::{BTreeMap, BTreeSet};

/// Every distinct registered row is evaluated once against the tree and machine now; each that differs is looked up
/// in the reverse index. Returns the (test, key) of every registration with a changed row.
pub fn changed_registrations(db: &Db, evaluator: &Evaluator) -> Result<BTreeSet<(String, String)>, String> {
    db.read(|store| {
        let mut by_name: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for row in store.query("row_hashes", None, &[], None, None).map_err(Db::kit)? {
            by_name.entry((text_of(&row, "kind"), text_of(&row, "name"))).or_default().push(text_of(&row, "hash"));
        }
        let mut affected = BTreeSet::new();
        for ((kind, name), hashes) in by_name {
            // A group's hash now depends on which stored group it is, so each stored hash is evaluated.
            let changed: Vec<&String> = hashes.iter().filter(|h| evaluator.current(&Row::new(&kind, name.clone(), h.as_str())) != **h).collect();
            for hash in changed {
                let which = all_eq("paths", &[("kind", &kind), ("name", &name), ("hash", hash)]);
                for row in store.query("paths", Some(&which), &[], None, None).map_err(Db::kit)? {
                    affected.insert((text_of(&row, "test"), text_of(&row, "key")));
                }
            }
        }
        Ok(affected)
    })
    .map_err(|e| e.to_string())
}
