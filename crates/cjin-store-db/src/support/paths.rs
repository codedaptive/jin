use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, unread_stored, Unmet, MISSING};
use crate::pruning::exists::exists;
use super::{owner_words::owner_words, predicates::*, registered_keys::registered_keys, set_cache::SetCache};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use cjin_rows::{Row, GROUP};
use cjin_store::Paths;
use std::collections::{BTreeSet, HashMap};
mod damaged_set_holders;
use damaged_set_holders::damaged_set_holders;
impl Paths for Database {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        self.read("groups_of", |store| {
                let mut out: HashMap<(String, String), Vec<Row>> = HashMap::new();
                let mut sets = SetCache::default();
                for (name, hash) in wanted {
                    if cjin_rows::old_startup_runner(name).is_some() {
                        continue;
                    }
                    let key = (name.clone(), hash.clone());
                    let links = self.links_of(store, "group", name, Some(hash))?;
                    let rows = self.stored_members(store, name, hash)?;
                    if links.is_empty() && !rows.is_empty() {
                        out.entry(key.clone()).or_default().extend(rows);
                    }
                    for (_, _, digest) in links {
                        if let Some(rows) = digest.map_or(Ok(None), |id| sets.rows(self, store, &id))? {
                            out.insert(key.clone(), rows.to_vec());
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
                let (mut damaged, unread) = damaged_set_holders(store)?;
                self.meet(unread);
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
                    out.extend(self.direct_readers(store, &kind, &name, hash.as_deref())?);
                    let reached = self.holders(store, &kind, &name, hash.as_deref())?.into_iter();
                    for (scope, owner, key) in reached.chain(std::mem::take(&mut damaged)) {
                        match scope.as_str() {
                            "test" => { out.insert((owner, key)); }
                            "group" if !built(&owner, &key) => next.push((GROUP.to_string(), owner, Some(key))),
                            _ => {}
                        }
                    }
                }
                Ok(out)
            })
            .map_err(|e| self.failure(call, e))
    }

    fn direct_readers(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String)>, DbError> {
        let mut pairs = vec![("kind", kind), ("name", name)];
        pairs.extend(hash.map(|h| ("hash", h)));
        let found = store.query("paths", Some(&all_eq("paths", &pairs)), &[], None, None).map_err(Db::kit)?;
        let mut readers = BTreeSet::new();
        for row in &found {
            if let Some(reader) = self.met(reader_of(row, name)) {
                readers.insert(reader);
            } else if let Ok(test) = row.text_in("test", "test") {
                readers.extend(registered_keys(store, test)?.into_iter().map(|key| (test.to_owned(), key)));
            }
        }
        Ok(readers)
    }

    fn groups_holding(&self, store: &dyn RowStore, kind: &str, name: &str, hash: Option<&str>)
        -> Result<BTreeSet<(String, String)>, DbError> {
        let mut member = vec![("kind", kind), ("member", name)];
        member.extend(hash.map(|h| ("member_hash", h)));
        let found = store.query("groups", Some(&all_eq("groups", &member)), &[], None, None).map_err(Db::kit)?;
        let mut groups = BTreeSet::new();
        for (group, key) in found.iter().filter_map(|row| self.met(holder_of(row))) {
            if !exists(store, "input_links", &[("scope", "group"), ("owner", &group), ("key", &key)])? {
                groups.insert((group, key));
            }
        }
        Ok(groups)
    }
}

fn reader_of(row: &StorageRow, target: &str) -> Result<(String, String), Unmet> {
    pair_of(row, ["test", "key"], |test, reason| {
        let Some(test) = test else {
            let path = ["kind", "name", "hash", "test", "key"].map(|c| row.get(c).cloned());
            return unread_stored("paths", path.into(), target, MISSING, reason);
        };
        let link = vec![Some(Text("test".into())), Some(Text(test.into())), row.get("key").cloned()];
        unread_input("input_links", link, test, reason)
    })
}

fn holder_of(row: &StorageRow) -> Result<(String, String), Unmet> {
    pair_of(row, ["name", "hash"], |name, reason| {
        let owner = name.map_or_else(|| "the store's groups".into(), |name| owner_words("group", name));
        let group = ["name", "hash"].map(|c| row.get(c).cloned());
        unread_stored("groups", group.into(), &owner, MISSING, reason)
    })
}

fn pair_of(row: &StorageRow, [first, second]: [&str; 2], damage: impl FnOnce(Option<&str>, &str) -> Unmet)
    -> Result<(String, String), Unmet> {
    match (row.text_in(first, first), row.text_in(second, second)) {
        (Ok(a), Ok(b)) => Ok((a.into(), b.into())),
        (Ok(a), Err(reason)) => Err(damage(Some(a), &reason)),
        (Err(reason), Ok(_)) => Err(damage(None, &reason)),
        (Err(a), Err(b)) => Err(damage(None, &format!("{a}; {b}"))),
    }
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;
