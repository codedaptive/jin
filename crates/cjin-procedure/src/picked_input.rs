use crate::builds_from_once::BuildsFromOnce;
use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::{RunnerConfig, TestCase, ToolFault};
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn picked_input(&self, runner: &RunnerConfig, target: &str, picked: &Selection) -> Result<bool, RunFault> {
        if picked.files.is_empty() && picked.uncertain.is_empty() {
            return Ok(false);
        }
        let source = cjin_cases::source_key(&runner.name, target);
        let adapter = self.world.runners.runner(&runner.kind);
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        let built_from_pick = |case: &TestCase| {
            picked.files.keys().chain(picked.uncertain.keys()).any(|file| once.ask(case, file) == Some(true))
        };
        if let Some(listed) = self.listed.get(&source) {
            return Ok(listed.iter().any(|l| l.file.ends_with('/') && built_from_pick(&l.case)));
        }
        let now = |row: &cjin_rows::Row| self.world.rows.current(row);
        let Some(inventory) = cjin_discovery::matching_listing(self.world.store, &source, &now)? else {
            return Ok(true);
        };
        for case in inventory.tests.iter().filter_map(|test| TestCase::parse(test, runner)) {
            let file = adapter.file_of(&case).map_err(|e| {
                let RunFault::Failed(text) = &e else { return e };
                if ToolFault::from_text(text).is_some() {
                    return e;
                }
                RunFault::Failed(ToolFault::internal().error(text.strip_prefix("4:").or_else(|| text.strip_prefix("3:")).unwrap_or(text)))
            })?;
            if file.ends_with('/') && built_from_pick(&case) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
