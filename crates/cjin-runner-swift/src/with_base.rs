use crate::{Swift, TestBuilds};

impl Swift<'_> {
    pub fn with_base(mut self, commit: Option<String>) -> Self {
        let commit = if self.planning { None } else { commit };
        self.builds = TestBuilds::new(self.ctx.state, self.ctx.evaluator.top(), commit);
        self
    }
}
