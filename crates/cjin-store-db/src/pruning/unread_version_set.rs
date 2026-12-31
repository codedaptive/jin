use crate::calls::unmet::{unread_stored, Unmet, LEFT_AS_IT_IS};
use ccsrv_db::persistence_kit::StorageRow;

pub(super) fn unread_version_set(row: &StorageRow, errors: [Option<&String>; 3]) -> Option<Unmet> {
    let reasons: Vec<_> = errors.into_iter().flatten().map(String::as_str).collect();
    if reasons.is_empty() {
        return None;
    }
    let identity = vec![row.get("id").cloned()];
    Some(unread_stored("version_sets", identity, "the store's version sets", LEFT_AS_IT_IS, &reasons.join("; ")))
}
