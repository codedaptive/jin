use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn unrun_ignored(&self, id: &str, level: &str) -> Result<Vec<String>, String> {
        let mut tests = Vec::new();
        for test in &self.ignored {
            if self.ignored_owner(test, id, level)?.is_some() {
                tests.push(test.clone());
            }
        }
        crate::without_pass::without_pass(self.world, tests)
    }
}
