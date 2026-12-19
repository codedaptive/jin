use super::{group_keys::group_keys, Key};
use cjin_rows::Row;

pub(super) fn replaced(old: Option<&[Row]>, rows: &[Row], groups: &mut Vec<Key>) {
    if let Some(previous) = old.filter(|v| *v != rows) {
        groups.extend(group_keys(previous));
    }
}
