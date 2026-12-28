use crate::{Swift, TestBuilds};
use cjin_runner::commit_met;

impl Swift<'_> {
    pub fn with_base(mut self, base: Option<String>) -> Self {
        let top = self.ctx.evaluator.top();
        let resolved = if self.planning { None } else { base.map(|rev| commit_met(top, &rev)) };
        let commit = match resolved {
            Some(Ok(commit)) => Some(commit),
            Some(Err(step)) => {
                self.base_fault = Some(step);
                None
            }
            None => None,
        };
        self.builds = TestBuilds::new(self.ctx.state, top, commit);
        self
    }
}
