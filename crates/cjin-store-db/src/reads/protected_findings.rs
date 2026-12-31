use super::decode_rows::decode_rows;
use super::finding_owner::finding_owner;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, NOT_SHOWN};
use ccsrv_db::persistence_kit::{RowStore, StorageRow};
use ccsrv_db::{Db, DbError};
use std::collections::BTreeSet;

const TEXT_COLUMNS: [&str; 5] = ["id", "kind", "test", "files", "message"];

pub(crate) fn protected_findings(
    store: &dyn RowStore, ids: &BTreeSet<String>, unread: &mut Vec<Unmet>,
) -> Result<(BTreeSet<String>, Option<i64>), DbError> {
    let mut protected = BTreeSet::new();
    let mut latest = None;
    let columns = [&TEXT_COLUMNS[..], &["time"]].concat();
    for row in store.query_projected("findings", &columns, None, &[], None, None).map_err(Db::kit)? {
        latest = latest.max(row.int_in("time", "time").ok());
        let Some(reason) = damage(&row) else { continue };
        let owner = finding_owner(&row);
        unread.push(unread_stored("findings", vec![row.get("id").cloned()], &owner, NOT_SHOWN, &reason));
        protected.extend(row.text_in("id", "id").ok().and_then(|id| ids.get(id)).cloned());
    }
    Ok((protected, latest))
}

fn damage(row: &StorageRow) -> Option<String> {
    let mut reasons: Vec<String> =
        TEXT_COLUMNS.iter().filter_map(|column| row.text_in(column, column).err()).collect();
    reasons.extend(row.int_in("time", "time").err());
    reasons.extend(unparsed_inputs(row));
    (!reasons.is_empty()).then(|| reasons.join("; "))
}

fn unparsed_inputs(row: &StorageRow) -> Option<String> {
    let pending = row.text_in("kind", "kind").ok()? == "pending" && !row.text_in("test", "test").ok()?.is_empty();
    if !pending {
        return None;
    }
    decode_rows(row.text_in("files", "files").ok()?).err().map(|_| "its files cannot be parsed".into())
}

#[cfg(test)]
#[path = "protected_findings_tests.rs"]
mod tests;
