use cjin_rows::{WatchJudge, WatchRoots};

#[derive(Clone, Copy)]
pub struct TableWatch<'a> {
    pub judge: &'a dyn WatchJudge,
    pub roots: &'a dyn WatchRoots,
}
