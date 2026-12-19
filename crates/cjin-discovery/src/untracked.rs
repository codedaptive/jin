use cjin_rows::{Row, ABSENT, DIRECTORY, WT};

pub(super) fn untracked<'a>(rows: &'a [Row], tracked: &'a dyn Fn(&str) -> bool) -> impl Iterator<Item = &'a str> {
    rows.iter().filter(|r| r.kind == WT && r.hash != ABSENT && r.hash != DIRECTORY && !tracked(&r.name)).map(|r| r.name.as_str())
}
