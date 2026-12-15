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
                self.visit(store, "group", &[], |owners, ids, rows| {
                    for owner in owners {
                        out.insert(owner, ids.iter().map(|&i| rows[i].clone()).collect());
                    }
                })?;
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }

    /// Every (test, key) registered on worktree path `name` at `hash` (any hash when None), directly or through a group
    /// that holds it.
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of(cjin_rows::WT, name, hash)
    }

    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of(kind, name, None)
    }
}

impl Database {
    /// Every (test, key) registered on a row of `kind` and `name` at `hash` (any hash when None), directly or through a
    /// group that holds it.
    fn readers_of(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.0
            .read(|store| {
                let matches = |row: &Row| row.kind == kind && row.name == name
                    && hash.is_none_or(|h| h == row.hash);
                let mut groups = BTreeSet::new();
                let mut member = vec![("kind", kind), ("member", name)];
                if let Some(hash) = hash { member.push(("member_hash", hash)); }
                for group in store.query("groups", Some(&all_eq("groups", &member)), &[], None, None).map_err(Db::kit)? {
                    groups.insert(Row::new(cjin_rows::GROUP, text_of(&group, "name"), text_of(&group, "hash")));
                }
                self.visit(store, "group", &[], |owners, ids, rows| {
                    if ids.iter().any(|&i| matches(&rows[i])) {
                        groups.extend(owners.into_iter().map(|(n, h)| Row::new(cjin_rows::GROUP, n, h)));
                    }
                })?;
                let mut out = self.select_inputs(store, |r| matches(r) || groups.contains(r))?;
                let mut pairs = vec![("kind", kind), ("name", name)];
                if let Some(hash) = hash { pairs.push(("hash", hash)); }
                let direct = all_eq("paths", &pairs);
                let via = groups.iter().map(|g| all_eq("paths", &[("kind", &g.kind), ("name", &g.name), ("hash", &g.hash)]));
                for which in std::iter::once(direct).chain(via) {
                    for r in store.query("paths", Some(&which), &[], None, None).map_err(Db::kit)? {
                        out.insert((text_of(&r, "test"), text_of(&r, "key")));
                    }
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }
}
