use crate::outside_moved::outside_moved;
use cjin_repo::FileStates;
use cjin_rows::{never_equal, Row, RowSource, OUT, WT};
use cjin_store::Receipt;

pub(crate) fn reaches(row: &Row, receipt: Option<&Receipt>, states: &FileStates, rows: &dyn RowSource) -> bool {
    let name = row.name.as_str();
    match row.kind.as_str() {
        WT => receipt.and_then(|r| r.files.get(name)).is_none_or(|state| never_equal(state) || state != states.file(name)),
        OUT => receipt.and_then(|r| r.outside.get(name)).is_none_or(|hash| outside_moved(rows, name, hash)),
        _ => false,
    }
}
