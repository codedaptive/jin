use ccsrv_db::persistence_kit::{Column, StoragePredicate::{self, And, Eq, IsNull}, StorageRow, TypedValue::Null};

pub(crate) fn row_match(table: &str, row: &StorageRow) -> StoragePredicate {
    And(row.values.iter().map(|(name, value)| {
        let column = Column::new(table, name.clone());
        match value {
            Null => IsNull(column),
            _ => Eq(column, value.clone()),
        }
    }).collect())
}

#[cfg(test)]
#[path = "row_match_tests.rs"]
mod tests;
