use cjin_execution::Execution;
use cjin_runner::UnseenProgram;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub struct Pytest<'a> {
    pub ctx: Execution<'a>,
    pub(crate) notes: Mutex<BTreeSet<String>>,
    unseen: Mutex<Vec<UnseenProgram>>,
}

impl<'a> Pytest<'a> {
    pub fn new(ctx: Execution<'a>) -> Self {
        Self { ctx, notes: Default::default(), unseen: Default::default() }
    }

    pub(super) fn record_unseen(&self, program: UnseenProgram) {
        let mut unseen = self.unseen.lock().unwrap_or_else(|e| e.into_inner());
        if !unseen.contains(&program) {
            unseen.push(program);
        }
    }

    pub fn unseen_programs(&self) -> Vec<UnseenProgram> {
        self.unseen.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
