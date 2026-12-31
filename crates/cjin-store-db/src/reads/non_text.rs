use ccsrv_db::persistence_kit::{Column, StoragePredicate, TypedValue};

pub(super) fn non_text(table: &str, field: &str) -> StoragePredicate {
    let column = Column::new(table, field);
    StoragePredicate::Or(vec![
        StoragePredicate::IsNull(column.clone()),
        StoragePredicate::Lt(column.clone(), TypedValue::Text(String::new())),
        StoragePredicate::Gte(column, TypedValue::Blob(Vec::new())),
    ])
}

#[cfg(test)]
#[path = "non_text_tests.rs"]
mod tests;
