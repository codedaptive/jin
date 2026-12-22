use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError};
use std::collections::BTreeSet;

pub(super) fn unreadable_sets(store: &dyn RowStore) -> Result<BTreeSet<String>, DbError> {
    let digests: Vec<String> = store.query_projected("input_sets", &["digest"], None, &[], None, None)
        .map_err(Db::kit)?.iter().map(|set| text_of(set, "digest")).collect();
    let names: Vec<&str> = digests.iter().map(String::as_str).collect();
    let usable = super::usable_sets::usable_sets(store, &names, None)?;
    Ok(digests.into_iter().filter(|digest| !usable.contains(digest)).collect())
}
