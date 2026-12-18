use crate::untracked::untracked;
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::StoredInventory;

pub(crate) fn reads_hold(inv: &StoredInventory, current: &dyn Fn(&Row) -> String, tracked: &dyn Fn(&str) -> bool) -> bool {
    !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty() && untracked(&inv.rows, tracked).next().is_none()
}
