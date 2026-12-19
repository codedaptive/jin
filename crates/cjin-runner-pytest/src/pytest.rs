use cjin_execution::Execution;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub struct Pytest<'a> {
    pub ctx: Execution<'a>,
    pub(crate) protected: Mutex<BTreeSet<String>>,
    pub(crate) faults: cjin_runner::TracerFaults,
}

impl<'a> Pytest<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, protected: Default::default(), faults: Default::default() }
    }

    pub fn tracer_faults(&self) -> Vec<(String, Vec<String>)> {
        self.faults.list()
    }
    pub fn protected(&self) -> Vec<String> {
        self.protected.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().collect()
    }
}
