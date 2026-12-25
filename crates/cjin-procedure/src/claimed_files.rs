use cjin_rows::{Row, CLAIM};
use std::collections::BTreeSet;

pub(crate) fn claimed_files(
    reaching: Vec<String>, newest: &[Row], changed: &[String], read_late: &dyn Fn(&str) -> bool,
) -> BTreeSet<String> {
    let mut claimed: BTreeSet<String> = reaching.into_iter().collect();
    claimed.extend(newest.iter().filter(|row| row.kind == CLAIM).map(|row| row.name.clone()));
    claimed.extend(changed.iter().filter(|file| read_late(file)).cloned());
    claimed
}
