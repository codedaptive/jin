use super::Key;
use cjin_rows::Row;

pub(super) fn group_keys(rows: &[Row]) -> impl Iterator<Item = Key> + '_ {
    rows.iter().filter(|r| r.kind == cjin_rows::GROUP).map(|r| (r.name.clone(), r.hash.clone()))
}
