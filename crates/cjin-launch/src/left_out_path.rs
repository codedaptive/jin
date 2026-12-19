use crate::Launch;
use cjin_rows::{Row, LIST, STAT, WT};

pub(super) fn left_out_path<'a>(launch: &'a Launch, rows: impl IntoIterator<Item = &'a Row>) -> Option<&'a String> {
    rows.into_iter().find_map(|row| match row.kind.as_str() {
        WT | STAT | LIST => launch.left_out.get(&row.name).or_else(|| launch.left_out_folders.get(&row.name)),
        _ => None,
    })
}
