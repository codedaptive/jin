use super::{OwnWrite, Written};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Stamp = Box<dyn Fn(&Path) -> Option<Written> + Send + Sync>;

pub struct Rewrites {
    pub before: cjin_rows::BeforeRun,
    pub modes: BTreeMap<String, u32>,
    pub made: BTreeMap<PathBuf, Written>,
    pub locks: BTreeMap<String, OwnWrite>,
    pub stamp: Stamp,
}
