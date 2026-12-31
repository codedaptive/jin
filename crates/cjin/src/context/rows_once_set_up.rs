use super::RowsOnce;
use cjin_evaluator::Evaluator;
use std::sync::LazyLock;

impl RowsOnce {
    pub(crate) fn set_up(&self) -> Result<&Evaluator, String> {
        LazyLock::force(&self.done).as_ref().map_err(Clone::clone)
    }
}
