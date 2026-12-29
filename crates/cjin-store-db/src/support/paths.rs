use crate::pruning::exists::exists;
use super::predicates::*;
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::text_of;
use ccsrv_db::{Db, DbError};
use cjin_rows::{Row, GROUP};
use std::collections::{BTreeSet, HashMap};
use cjin_store::*;
use super::set_cache::SetCache;

impl Paths for Database {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        self.read("groups_of", |store| {
                let mut out: HashMap<(String, String), Vec<Row>> = HashMap::new();
                let mut sets = SetCache::default();
                for (name, hash) in wanted {
                    if cjin_rows::old_startup_runner(name).is_some() {
                        continue;
                    }
                    let which = all_eq("groups", &[("name", name), ("hash", hash)]);
                    for row in store.query("groups", Some(&which), &[], None, None).map_err(Db::kit)? {
                        let member = Row::new(&text_of(&row, "kind"), text_of(&row, "member"), text_of(&row, "member_hash"));
                        out.entry((name.clone(), hash.clone())).or_default().push(member);
                    }
                    for (_, _, digest) in self.links_of(store, "group", name, Some(hash))? {
                        let key = (name.clone(), hash.clone());
                        if let Some(rows) = digest.map_or(Ok(None), |id| sets.rows(self, store, &id))? {
                            out.insert(key, rows.to_vec());
                        } else {
                            out.remove(&key);
                        }
                    }
                }
                Ok(out)
            })
            .map_err(|e| self.failure("groups_of", e))
    }

    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of("tests_for_paths", cjin_rows::WT, name, hash, false)
    }

    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of("readers", kind, name, None, kind != cjin_rows::OUT)
    }

    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        self.readers_of("built_from", kind, name, hash, false)
    }
}

impl Database {
    fn readers_of(&self, call: &str, kind: &str, name: &str, hash: Option<&str>, observed: bool) -> Result<BTreeSet<(String, String)>, String> {
        self.read(call, |store| {
                let mut out = BTreeSet::new();
                let mut seen = BTreeSet::new();
                let mut next = vec![(kind.to_string(), name.to_string(), hash.map(str::to_string))];
                while let Some((kind, name, hash)) = next.pop() {
                    if kind == GROUP && cjin_rows::old_startup_runner(&name).is_some() {
                        continue;
                    }
                    if !seen.insert((kind.clone(), name.clone(), hash.clone())) {
                        continue;
                    }
                    let built = |group: &str, key: &str| observed && cjin_rows::is_build_group(&Row::new(GROUP, group, key));
                    for group in self.groups_holding(store, &kind, &name, hash.as_deref())? {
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
            .map_err(|e| self.failure(call, e))
    }

    fn groups_holding(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String)>, DbError> {
        let mut member = vec![("kind", kind), ("member", name)];
        member.extend(hash.map(|h| ("member_hash", h)));
        let found = store.query("groups", Some(&all_eq("groups", &member)), &[], None, None).map_err(Db::kit)?;
        let mut groups = BTreeSet::new();
        for row in &found {
            let (group, key) = (text_of(row, "name"), text_of(row, "hash"));
            if !exists(store, "input_links", &[("scope", "group"), ("owner", &group), ("key", &key)])? {
                groups.insert((group, key));
            }
        }
        Ok(groups)
    }
}
