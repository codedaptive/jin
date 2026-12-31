use super::{lock_tracked::lock_tracked, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn locked(&self, workspace: &Path) -> bool {
        lock_tracked(self.ctx.evaluator.top(), self.ctx.tracked, workspace)
    }
}
