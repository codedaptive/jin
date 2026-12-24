use cjin_evaluator::Evaluator;
use std::sync::LazyLock;

type SetUp = Box<dyn FnOnce() -> Result<Evaluator, String> + Send>;

pub(crate) struct RowsOnce {
    pub(super) done: LazyLock<Result<Evaluator, String>, SetUp>,
}

impl RowsOnce {
    pub(crate) fn new(evaluator: Evaluator) -> Self {
        Self { done: LazyLock::new(Box::new(move || evaluator.set_up().map_err(crate::worktree_unresolved::worktree_unresolved))) }
    }
}
