use cjin_execution::Execution;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub struct Pytest<'a> {
    pub ctx: Execution<'a>,
    pub(crate) notes: Mutex<BTreeSet<String>>,
    pub(crate) protected: Mutex<BTreeSet<String>>,
}

impl<'a> Pytest<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, notes: Default::default(), protected: Default::default() }
    }

    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
