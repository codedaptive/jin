use crate::calls::readable_call::TypedRow;
use crate::observation_reads::feedback_id::feedback_id;
use ccsrv_db::persistence_kit::StorageRow;

pub(crate) fn finding_owner(row: &StorageRow) -> String {
    if let Some(test) = row.text_in("test", "test").ok().filter(|test| !test.is_empty()) {
        return test.into();
    }
    match (row.text_in("id", "id"), row.text_in("kind", "kind"), row.text_in("files", "tests")) {
        (Ok(id), Ok(kind), Ok(tests)) if feedback_id(kind, tests) == id => tests.lines().find(|test| !test.is_empty()),
        _ => None,
    }.unwrap_or("the store's findings").into()
}

#[cfg(test)]
#[path = "finding_owner_tests.rs"]
mod tests;
