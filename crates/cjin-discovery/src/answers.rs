use crate::failure_of::failure_of;
use crate::reads_hold::reads_hold;
use cjin_rows::Row;
use cjin_store::StoredInventory;

pub fn answers(inv: &StoredInventory, current: &dyn Fn(&Row) -> String, tracked: &dyn Fn(&str) -> bool) -> bool {
    failure_of(inv).is_none() && reads_hold(inv, current, tracked)
}
