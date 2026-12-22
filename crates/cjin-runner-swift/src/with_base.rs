use crate::{Swift, TestBuilds};
use cjin_runner::commit_of;

impl Swift<'_> {
    pub fn with_base(mut self, base: Option<String>) -> Self {
        let top = self.ctx.evaluator.top();
        let resolved = if self.planning { None } else { base.map(|rev| commit_of(top, &rev)) };
        let commit = match resolved {
            Some(Ok(commit)) => Some(commit),
            Some(Err(fault)) => {
                self.base_fault = Some(fault);
                None
            }
            None => None,
        };
        self.builds = TestBuilds::new(self.ctx.state, top, commit);
        self
    }
}
