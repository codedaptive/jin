use super::{chunk::CHUNK, file_time_row::FileTimeRow, predicates::all_eq};
use crate::calls::unmet::{Unmet, MISSING};
use ccsrv_db::persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};
use std::collections::HashMap;

pub(super) fn file_times(
    store: &dyn RowStore, files: &[(String, String)], unread: &mut Vec<Unmet>,
) -> Result<HashMap<(String, String), i64>, DbError> {
    let mut times = HashMap::new();
    let order = [OrderClause::descending(Column::new("file_times", "serial"))];
    for chunk in files.chunks(CHUNK) {
        let which = StoragePredicate::Or(chunk.iter().map(|(source, file)| {
            all_eq("file_times", &[("source", source), ("file", file)])
        }).collect());
        for row in store.query("file_times", Some(&which), &order, None, None).map_err(Db::kit)? {
            match FileTimeRow::read(&row) {
                Ok(time) => {
                    times.entry((time.source.to_owned(), time.file.to_owned())).or_insert(time.duration_ms);
                }
                Err(reason) => unread.push(FileTimeRow::damage(&row, MISSING, &reason)),
            }
        }
    }
    Ok(times)
}
