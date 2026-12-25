use cjin_execution::Execution;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

pub(crate) type LearnedVersions = BTreeMap<(String, String), Option<Vec<(String, String)>>>;

pub struct Pytest<'a> {
    pub ctx: Execution<'a>,
    pub(crate) notes: Mutex<BTreeSet<String>>,
    pub(crate) protected: Mutex<BTreeSet<String>>,
    pub(crate) versions: Mutex<LearnedVersions>,
}

impl<'a> Pytest<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, notes: Default::default(), protected: Default::default(), versions: Default::default() }
    }

    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
