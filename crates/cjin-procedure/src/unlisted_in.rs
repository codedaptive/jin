use crate::prove::Run;
use crate::scope::within;
use cjin_nodes::ROOT;

impl Run<'_> {
    pub(crate) fn unlisted_in(&self, id: &str) -> usize {
        self.unlisted.iter().filter(|case| {
            let Some(runner) = self.world.config.runner(&case.runner) else { return false };
            if !self.scope.near(id, case) {
                return false;
            }
            let file = self.world.runners.runner(&runner.kind).file_of(case).ok();
            id == ROOT || file.is_none_or(|f| within(&self.scope.node(id).paths, &f))
        }).count()
    }
}
