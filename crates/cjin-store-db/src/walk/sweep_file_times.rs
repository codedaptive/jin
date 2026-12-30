use crate::calls::readable_call::TypedRow;
use crate::calls::row_match::row_match;
use crate::calls::unmet::{Unmet, LEFT_AS_IT_IS, PRUNE_REMOVED};
use crate::support::{file_time_row::FileTimeRow, listed_tests::listed_tests, predicates::eq};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue::Text};
use ccsrv_db::{Db, DbError};
use cjin_store::lists_file;
use std::collections::HashMap;

pub(super) fn sweep_file_times(
    store: &dyn RowStore, after: &[String], unread: &mut Vec<Unmet>,
) -> Result<Option<Vec<String>>, DbError> {
    let column = Column::new("file_times", "source");
    let which = after.first().map(|last| StoragePredicate::Gt(column.clone(), Text(last.clone())));
    let order = [OrderClause::ascending(column)];
    let next = store.query("file_times", which.as_ref(), &order, Some(1), None).map_err(Db::kit)?;
    let Some(row) = next.first() else { return Ok(None) };
    let source = match row.text_in("source", "source") {
        Ok(source) => source,
        Err(reason) => {
            unread.push(FileTimeRow::damage(row, PRUNE_REMOVED, &reason));
            store.delete("file_times", &row_match("file_times", row)).map_err(Db::kit)?;
            return Ok(Some(after.to_vec()));
        }
    };
    let listings = listed_tests(store, source, unread)?;
    let listed = |file: &str| listings.iter().any(|inv| lists_file(&inv.tests, &inv.test_files, file));
    let which = eq("file_times", "source", source);
    let order = [OrderClause::descending(Column::new("file_times", "serial"))];
    let rows = store.query("file_times", Some(&which), &order, None, None).map_err(Db::kit)?;
    let mut newest = HashMap::new();
    for row in &rows {
        let remove = match FileTimeRow::read(row) {
            Ok(time) => {
                let serial = newest.entry(time.file).or_insert(time.serial);
                *serial > time.serial || !listed(time.file)
            }
            Err(reason) => {
                let linked = row.text_in("file", "file").is_ok_and(|file| {
                    !newest.contains_key(file) && listed(file)
                });
                let meaning = if linked { LEFT_AS_IT_IS } else { PRUNE_REMOVED };
                unread.push(FileTimeRow::damage(row, meaning, &reason));
                !linked
            }
        };
        if remove {
            store.delete("file_times", &row_match("file_times", row)).map_err(Db::kit)?;
        }
    }
    Ok(Some(vec![source.to_owned()]))
}
