use super::builds_of::builds_of;
use super::observed_of::observed_of;
use ccsrv_db::persistence_kit::{RowStore, StorageRow, TypedValue::{Int, Text}};
use ccsrv_db::DbError;
use cjin_store::Observed;
use std::collections::{BTreeSet, HashMap};

pub(super) fn observed_in(
    store: &dyn RowStore,
    rows: &[StorageRow],
    retained: bool,
) -> Result<HashMap<(String, String), Observed>, DbError> {
    let mut ids = BTreeSet::new();
    let mut groups: HashMap<&str, Vec<StorageRow>> = HashMap::new();
    for row in rows {
        let Some(Text(test)) = row.get("test") else { continue };
        if let Some(Int(id)) = row.get("versions") {
            if *id != 0 {
                ids.insert(*id);
            }
        }
        groups.entry(test).or_default().push(row.clone());
    }
    let sets = if retained && !ids.is_empty() {
        builds_of(store, &ids)?
    } else {
        HashMap::new()
    };
    let mut out = HashMap::new();
    for (test, group) in groups {
        out.extend(observed_of(test, &group, retained.then_some(&sets)));
    }
    Ok(out)
}
