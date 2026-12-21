use crate::{Swift, TestBuilds};
use cjin_runner::commit_of;

impl Swift<'_> {
    pub fn with_base(mut self, base: Option<String>) -> Self {
        let top = self.ctx.evaluator.top();
        let commit = if self.planning { None } else { base.and_then(|rev| commit_of(top, &rev, None)) };
        self.builds = TestBuilds::new(self.ctx.state, top, commit);
        self
    }
}
