use cjin_evaluator::Evaluator;
use std::sync::{Mutex, OnceLock};

pub(crate) struct RowsOnce {
    pub(super) pending: Mutex<Option<Evaluator>>,
    pub(super) done: OnceLock<Result<Evaluator, String>>,
}

impl RowsOnce {
    pub(crate) fn new(evaluator: Evaluator) -> Self {
        Self { pending: Mutex::new(Some(evaluator)), done: OnceLock::new() }
    }
}
