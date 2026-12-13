//! Paths in the repository database.
use super::predicates::*;
use super::Database;
use ccsrv_db::text_of;
use ccsrv_db::Db;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::BTreeSet;
use std::collections::HashMap;
impl Paths for Database {
    /// Every stored group's members, by (name, hash).
    fn all_groups(&self) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        self.0
            .read(|store| {
                let mut out: HashMap<(String, String), Vec<Row>> = HashMap::new();
                for row in store.query("groups", None, &[], None, None).map_err(Db::kit)? {
                    let member = Row::new(&text_of(&row, "kind"), text_of(&row, "member"), text_of(&row, "member_hash"));
                    out.entry((text_of(&row, "name"), text_of(&row, "hash"))).or_default().push(member);
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }

    /// Every (test, key) registered on worktree path `name` at `hash` (any hash when None), directly or through a group
    /// that holds it.
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.0
            .read(|store| {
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
}
/// Stores group (`name`, `hash`)'s members, inside the caller's transaction.
pub(super) fn save_group(
    store: &dyn ccsrv_db::persistence_kit::RowStore,
    name: &str,
    hash: &str,
    members: &[Row],
) -> Result<(), ccsrv_db::DbError> {
    for m in members {
        let fields = [
            ("name", name),
            ("hash", hash),
            ("kind", m.kind.as_str()),
            ("member", m.name.as_str()),
            ("member_hash", m.hash.as_str()),
        ];
        store.upsert("groups", values(&fields, &[]), &keys(&["name", "hash", "kind", "member"])).map_err(Db::kit)?;
    }
    Ok(())
}
