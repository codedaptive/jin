use super::RowsOnce;
use cjin_evaluator::Evaluator;

impl RowsOnce {
    pub(crate) fn set_up(&self) -> Result<&Evaluator, String> {
        self.done.get_or_init(|| {
            let pending = self.pending.lock().unwrap_or_else(|e| e.into_inner()).take();
            pending
                .ok_or_else(|| cjin_cases::ToolFault::internal().error("the worktree's rows were set up twice"))?
                .set_up()
                .map_err(crate::worktree_unresolved::worktree_unresolved)
        }).as_ref().map_err(Clone::clone)
    }
}
