use super::{observed_of::observed_of, output_rows::output_rows, sets_of::sets_of};
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::Text};
use ccsrv_db::DbError;
use cjin_store::{Recorded, RunnerKinds};
use std::collections::{BTreeSet, HashMap};

pub(crate) fn observed_in(
    store: &dyn RowStore,
    rows: &[StorageRow],
    lost: &HashMap<String, BTreeSet<String>>,
    kinds: &RunnerKinds,
) -> Result<HashMap<(String, String), Vec<Recorded>>, DbError> {
    let mut groups: HashMap<&str, Vec<StorageRow>> = HashMap::new();
    for row in rows {
        let Some(Text(test)) = row.get("test") else { continue };
        groups.entry(test).or_default().push(row.clone());
    }
    let sets = sets_of(store, rows)?;
    let outputs = output_rows(store, rows)?;
    let mut out = HashMap::new();
    let empty = BTreeSet::new();
    for (test, group) in groups {
        out.extend(observed_of(test, &group, Some(&sets), &outputs, lost.get(test).unwrap_or(&empty), kinds));
    }
    Ok(out)
}
