use super::sets_of::sets_of;
use super::observed_of::observed_of;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::DbError;
use cjin_store::Observed;
use std::collections::{BTreeSet, HashMap};

pub(crate) fn observed_in(
    store: &dyn RowStore,
    rows: &[StorageRow],
    lost: &HashMap<String, BTreeSet<String>>,
) -> Result<HashMap<(String, String), Observed>, DbError> {
    let mut groups: HashMap<&str, Vec<StorageRow>> = HashMap::new();
    for row in rows {
        let Some(Text(test)) = row.get("test") else { continue };
        groups.entry(test).or_default().push(row.clone());
    }
    let sets = Some(sets_of(store, rows)?);
    let mut out = HashMap::new();
    let empty = BTreeSet::new();
    for (test, group) in groups {
        out.extend(observed_of(test, &group, sets.as_ref(), lost.get(test).unwrap_or(&empty)));
    }
    Ok(out)
}
