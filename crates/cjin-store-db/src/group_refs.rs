use super::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use cjin_rows::GROUP;
use std::collections::HashSet;

pub(super) struct GroupRefs(HashSet<(String, String)>);

impl GroupRefs {
    pub(super) fn load(store: &dyn RowStore) -> Result<Self, DbError> {
        let mut refs = HashSet::new();
        for table in ["registration_rows", "inventory_rows"] {
            let which = eq(table, "kind", GROUP);
            let rows = store.query_projected(table, &["name", "hash"], Some(&which), &[], None, None).map_err(Db::kit)?;
            refs.extend(rows.iter().map(|row| (text_of(row, "name"), text_of(row, "hash"))));
        }
        Ok(Self(refs))
    }

    pub(super) fn keeps(&self, store: &dyn RowStore, name: &str, hash: &str) -> Result<bool, DbError> {
        let exists = |table, pairs: &[(&str, &str)]| {
            store.query(table, Some(&all_eq(table, pairs)), &[], Some(1), None).map(|r| !r.is_empty()).map_err(Db::kit)
        };
        if exists("input_links", &[("scope", "group"), ("owner", name), ("key", hash)])? {
            return Ok(false);
        }
        let group = [("kind", GROUP), ("name", name), ("hash", hash)];
        Ok(self.0.contains(&(name.into(), hash.into())) || exists("input_rows", &group)? || exists("paths", &group)?
            || exists("groups", &[("kind", GROUP), ("member", name), ("member_hash", hash)])?)
    }
}
