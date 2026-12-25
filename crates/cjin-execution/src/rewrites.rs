use super::{OwnWrite, Written};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Rewrites {
    pub before: cjin_rows::BeforeRun,
    pub modes: BTreeMap<String, u32>,
    pub made: BTreeMap<PathBuf, Written>,
    pub locks: BTreeMap<String, OwnWrite>,
    pub stamp: Box<dyn Fn(&Path) -> Option<Written> + Send + Sync>,
}
