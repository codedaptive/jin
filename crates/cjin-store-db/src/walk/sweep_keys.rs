use super::Walk;
use crate::support::chunk::CHUNK;
use crate::support::predicates::{all_eq, eq};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};
use ccsrv_db::{text_of, Db, DbError};

impl Walk {
    pub(super) fn sweep_keys<const N: usize>(
        store: &dyn RowStore, table: &str, columns: [&str; N], after: &[String],
        mut remove: impl FnMut([&str; N]) -> Result<bool, DbError>,
    ) -> Result<Option<Vec<String>>, DbError> {
        let order = columns.map(|name| OrderClause::ascending(Column::new(table, name)));
        let mut rows = Vec::new();
        for i in (0..N).rev() {
            let seek = (after.len() == N).then(|| {
                let mut terms: Vec<_> = (0..i).map(|j| eq(table, columns[j], &after[j])).collect();
                terms.push(StoragePredicate::Gt(Column::new(table, columns[i]), TypedValue::Text(after[i].clone())));
                StoragePredicate::And(terms)
            });
            rows.extend(store.query_projected(table, &columns, seek.as_ref(), &order, Some(CHUNK - rows.len()), None)
                .map_err(Db::kit)?);
            if seek.is_none() || rows.len() == CHUNK { break; }
        }
        let mut last = Vec::new();
        for row in &rows {
            let key = columns.map(|name| text_of(row, name));
            let fields = key.each_ref().map(String::as_str);
            if remove(fields)? {
                let pairs: Vec<_> = columns.into_iter().zip(fields).collect();
                store.delete(table, &all_eq(table, &pairs)).map_err(Db::kit)?;
            }
            last = key.into();
        }
        Ok((rows.len() == CHUNK).then_some(last))
    }
}
