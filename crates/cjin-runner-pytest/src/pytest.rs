use cjin_execution::Execution;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

type VersionsByRunner = BTreeMap<String, Vec<Option<Vec<(String, String)>>>>;

pub struct Pytest<'a> {
    pub(crate) versions: Mutex<VersionsByRunner>,
    pub ctx: Execution<'a>,
    pub(crate) protected: Mutex<BTreeSet<String>>,
}

impl<'a> Pytest<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, protected: Default::default(), versions: Default::default() }
    }

    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
