use crate::builds_from_once::BuildsFromOnce;
use crate::prove::Run;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase, ToolFault};

impl Run<'_> {
    pub(crate) fn picked_input(&self, runner: &RunnerConfig, target: &str, picked: &Selection) -> Result<bool, String> {
        if picked.files.is_empty() && picked.uncertain.is_empty() {
            return Ok(false);
        }
        let once = BuildsFromOnce::new(self.world);
        let source = format!("{}:{target}", runner.name);
        let adapter = self.world.runners.runner(&runner.kind);
        let built_from_pick = |case: &TestCase| {
            picked.files.keys().chain(picked.uncertain.keys()).any(|file| once.ask(case, file) == Some(true))
        };
        if let Some(listed) = self.listed.get(&source) {
            return Ok(listed.iter().any(|l| l.file.ends_with('/') && built_from_pick(&l.case)));
        }
        let now = |row: &cjin_rows::Row| self.world.rows.current(row);
        let Some(inventory) = cjin_discovery::matching_inventory(self.world.store, &source, &now)? else {
            return Ok(true);
        };
        for case in inventory.tests.iter().filter_map(|test| TestCase::parse(test, runner)) {
            let file = adapter.file_of(&case).map_err(|e| {
                if cjin_runner::ended_by_stop(&e) || cjin_runner::at_bound(&e) || ToolFault::from_text(&e).is_some() {
                    return e;
                }
                ToolFault::internal().error(e.strip_prefix("4:").or_else(|| e.strip_prefix("3:")).unwrap_or(&e))
            })?;
            if file.ends_with('/') && built_from_pick(&case) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
