use super::{unread_build, Stored};
use crate::calls::unmet::Unmet;
use crate::reads::list_cell::list_cell;
use crate::support::predicates::eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};

pub(in crate::reads) fn stored_files(
    store: &dyn RowStore, unit: &str, report: impl FnOnce(Unmet),
) -> Result<Stored<Vec<String>>, DbError> {
    let which = eq("build_writes", "unit", unit);
    let rows = store.query("build_writes", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(Stored::Absent) };
    match list_cell(row, "files", "files", |text| serde_json::from_str(text)) {
        Ok(files) => Ok(Stored::Readable(files)),
        Err(reason) => {
            report(unread_build(unit, None, &reason));
            Ok(Stored::Damaged)
        }
    }
}
