use super::{unread_build, Stored};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::Unmet;
use crate::reads::decode_row_cell::decode_row_cell;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate};
use ccsrv_db::{Db, DbError};
use cjin_rows::Row;

pub(in crate::reads) fn stored_build(
    store: &dyn RowStore, which: &StoragePredicate, unit: &str, artifact: &str, report: impl FnOnce(Unmet),
) -> Result<Stored<(Vec<Row>, String)>, DbError> {
    let rows = store.query("crate_builds", Some(which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(Stored::Absent) };
    match (decode_row_cell(row, "reads"), row.text_in("time", "time")) {
        (Ok(reads), Ok(time)) => Ok(Stored::Readable((reads, time.to_owned()))),
        (reads, time) => {
            let reason = [reads.err(), time.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
            report(unread_build(unit, Some(artifact), &reason));
            Ok(Stored::Damaged)
        }
    }
}
