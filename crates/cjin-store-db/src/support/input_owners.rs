use super::predicates::eq;
use super::set_members::set_members;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{Db, DbError};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(super) struct InputOwners {
    positions: Option<HashMap<usize, String>>,
}

impl InputOwners {
    pub(super) const FALLBACK: &str = "the store's input sets";

    pub(super) fn for_digest(store: &dyn RowStore, digest: Option<&TypedValue>) -> Result<String, DbError> {
        let Some(raw) = digest.filter(|v| !matches!(v, TypedValue::Null)) else {
            return Ok(Self::FALLBACK.into());
        };
        let which = StoragePredicate::And(vec![
            eq("input_links", "scope", "test"),
            StoragePredicate::Eq(Column::new("input_links", "digest"), raw.clone()),
        ]);
        let links = store.query_projected("input_links", &["owner", "digest"], Some(&which), &[], None, None).map_err(Db::kit)?;
        Ok(links.iter().filter(|link| link.get("digest") == Some(raw))
            .filter_map(|link| link.text_in("owner", "owner").ok()).min().unwrap_or(Self::FALLBACK).into())
    }

    pub(super) fn for_position<'a>(
        &'a mut self, store: &dyn RowStore, position: usize, swept: Option<&'a str>,
    ) -> Result<&'a str, DbError> {
        if self.positions.is_none() {
            self.positions = Some(tests_by_position(store)?);
        }
        Ok(self.positions.as_ref().and_then(|tests| tests.get(&position)).map(String::as_str)
            .or(swept).unwrap_or(Self::FALLBACK))
    }
}

fn tests_by_position(store: &dyn RowStore) -> Result<HashMap<usize, String>, DbError> {
    let which = eq("input_links", "scope", "test");
    let links = store.query_projected("input_links", &["owner", "digest"], Some(&which), &[], None, None).map_err(Db::kit)?;
    let mut tests: Vec<_> = links.iter().filter_map(|link| {
        Some((link.text_in("owner", "owner").ok()?, link.text_in("digest", "digest").ok()?))
    }).collect();
    tests.sort_unstable();
    let mut seen = HashSet::new();
    let mut owners = HashMap::new();
    for (test, digest) in tests {
        if !seen.insert(digest) { continue; }
        for position in set_members(store, digest)?.unwrap_or_default() {
            owners.entry(position).or_insert_with(|| test.to_owned());
        }
    }
    Ok(owners)
}
