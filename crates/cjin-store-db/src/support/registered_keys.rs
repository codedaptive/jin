use super::predicates::eq;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

pub(super) fn registered_keys(store: &dyn RowStore, test: &str) -> Result<BTreeSet<String>, DbError> {
    let which = eq("registrations", "test", test);
    let rows = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?;
    Ok(rows.iter().filter_map(|row| row.text_in("key", "key").ok().map(str::to_owned)).collect())
}
