use crate::support::predicates::{values, Values};
use ccsrv_db::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};

pub(in crate::support) struct Set {
    pub(in crate::support) kind: TypedValue,
    pub(in crate::support) links: Vec<Values>,
}

pub(in crate::support) fn projected_links(
    links: &[Values], columns: &[&str], which: Option<&StoragePredicate>,
) -> Vec<StorageRow> {
    fn matches(link: &Values, predicate: &StoragePredicate) -> bool {
        match predicate {
            StoragePredicate::Eq(column, value) => link.get(&column.name) == Some(value),
            StoragePredicate::And(all) => all.iter().all(|p| matches(link, p)),
            _ => unreachable!(),
        }
    }
    links.iter().filter(|link| which.is_none_or(|p| matches(link, p))).cloned().map(|mut link| {
        link.retain(|key, _| columns.contains(&key.as_str()));
        StorageRow::new(link)
    }).collect()
}

impl RowStore for Set {
    fn query_projected(
        &self, table: &str, columns: &[&str], which: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        if table == "input_links" {
            assert!(matches!(self.kind, TypedValue::Blob(_)));
            return Ok(projected_links(&self.links, columns, which));
        }
        assert_eq!((table, columns), ("input_sets", &["members"][..]));
        Ok(vec![StorageRow::new(values(&[("members", "[3]")], &[]))])
    }

    fn query(
        &self, table: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        assert_eq!(table, "input_rows");
        let mut row = values(&[("name", "file"), ("hash", "hash")], &[("position", 3)]);
        row.insert("kind".into(), self.kind.clone());
        Ok(vec![StorageRow::new(row)])
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { unreachable!() }
    fn insert(&self, _: &str, _: Values) -> StorageResult<RowHandle> { unreachable!() }
    fn upsert(&self, _: &str, _: Values, _: &[String]) -> StorageResult<RowHandle> { unreachable!() }
    fn update(&self, _: &str, _: Values, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { unreachable!() }
}

#[path = "for_digest_tests.rs"]
mod for_digest_tests;
#[path = "for_position_tests.rs"]
mod for_position_tests;
