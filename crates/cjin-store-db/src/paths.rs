//! Paths in the repository database: groups by key, and the readers of a row found through indexes.
use super::predicates::*;
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::text_of;
use ccsrv_db::{Db, DbError};
use cjin_rows::{Row, GROUP};
use std::collections::{BTreeSet, HashMap};
use cjin_store::*;

impl Paths for Database {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        self.0
            .read(|store| {
                let mut out: HashMap<(String, String), Vec<Row>> = HashMap::new();
                for (name, hash) in wanted {
                    let which = all_eq("groups", &[("name", name), ("hash", hash)]);
                    for row in store.query("groups", Some(&which), &[], None, None).map_err(Db::kit)? {
                        let member = Row::new(&text_of(&row, "kind"), text_of(&row, "member"), text_of(&row, "member_hash"));
                        out.entry((name.clone(), hash.clone())).or_default().push(member);
                    }
                    for (_, _, digest) in self.links_of(store, "group", name, Some(hash))? {
                        out.insert((name.clone(), hash.clone()), self.set_rows(store, &digest)?);
                    }
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }

    /// Every (test, key) registered on worktree path `name` at `hash` (any hash when None), directly or through a group
    /// that holds it.
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of(cjin_rows::WT, name, hash, false)
    }

    /// Only what a test was seen to read: never through a group of what it is built from (ruling 69), except for a
    /// declared outside file, whose builders are its readers too.
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of(kind, name, None, kind != cjin_rows::OUT)
    }

    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of(kind, name, hash, false)
    }
}

impl Database {
    /// Every (test, key) registered on a row of `kind` and `name` at `hash` (any hash when None), directly or through
    /// groups that hold it, found through the indexes of the old per-row tables and of the input sets. With
    /// `observed`, a group of what a test is built from is not followed (ruling 69): only what it was seen to read.
    fn readers_of(&self, kind: &str, name: &str, hash: Option<&str>, observed: bool) -> Result<BTreeSet<(String, String)>, String> {
        self.0
            .read(|store| {
                let mut out = BTreeSet::new();
                let mut seen = BTreeSet::new();
                let mut next = vec![(kind.to_string(), name.to_string(), hash.map(str::to_string))];
                while let Some((kind, name, hash)) = next.pop() {
                    if !seen.insert((kind.clone(), name.clone(), hash.clone())) {
                        continue;
                    }
                    let built = |group: &str, key: &str| observed && cjin_rows::is_build_group(&Row::new(GROUP, group, key));
                    for group in self.legacy_groups_holding(store, &kind, &name, hash.as_deref())? {
                        if !built(&group.0, &group.1) {
                            next.push((GROUP.to_string(), group.0, Some(group.1)));
                        }
                    }
                    let mut pairs = vec![("kind", kind.as_str()), ("name", name.as_str())];
                    pairs.extend(hash.as_deref().map(|h| ("hash", h)));
                    for r in store.query("paths", Some(&all_eq("paths", &pairs)), &[], None, None).map_err(Db::kit)? {
                        out.insert((text_of(&r, "test"), text_of(&r, "key")));
                    }
                    for (scope, owner, key) in self.holders(store, &kind, &name, hash.as_deref())? {
                        match scope.as_str() {
                            "test" => {
                                out.insert((owner, key));
                            }
                            "group" if !built(&owner, &key) => next.push((GROUP.to_string(), owner, Some(key))),
                            _ => {}
                        }
                    }
                }
                Ok(out)
            })
            .map_err(|e| e.to_string())
    }

    /// The (name, hash) of every group of the old `groups` table holding a member of `kind` and `name`.
    fn legacy_groups_holding(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String)>, DbError> {
        let mut member = vec![("kind", kind), ("member", name)];
        member.extend(hash.map(|h| ("member_hash", h)));
        let found = store.query("groups", Some(&all_eq("groups", &member)), &[], None, None).map_err(Db::kit)?;
        Ok(found.iter().map(|g| (text_of(g, "name"), text_of(g, "hash"))).collect())
    }
}
