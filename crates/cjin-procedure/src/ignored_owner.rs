use crate::prove::Run;
use crate::write::owner_file;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn ignored_owner(&self, test: &str, id: &str, level: &str) -> Result<Option<String>, cjin_runner::RunFault> {
        let case = self.world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
        if !case.is_some_and(|case| self.scope.near(id, &case)) {
            return Ok(None);
        }
        Ok(owner_file(self.world, &self.scope, test)?.filter(|file| {
            self.scope.owns(id, level, file) || self.scope.owns_product(id, level, file)
        }))
    }
}
