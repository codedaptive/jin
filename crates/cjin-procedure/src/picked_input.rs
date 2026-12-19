use crate::prove::Run;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase};

impl Run<'_> {
    pub(crate) fn picked_input(&self, runner: &RunnerConfig, target: &str, picked: &Selection) -> Result<bool, String> {
        if picked.files.is_empty() && picked.uncertain.is_empty() {
            return Ok(false);
        }
        let source = format!("{}:{target}", runner.name);
        let adapter = self.world.runners.runner(&runner.kind);
        let built_from_pick = |case: &TestCase| {
            picked.files.keys().chain(picked.uncertain.keys()).any(|file| adapter.builds_from(case, file) == Some(true))
        };
        if let Some(listed) = self.listed.get(&source) {
            return Ok(listed.iter().any(|l| l.file.ends_with('/') && built_from_pick(&l.case)));
        }
        let now = |row: &cjin_rows::Row| self.world.rows.current(row);
        let Some(inventory) = cjin_discovery::matching_inventory(self.world.store, &source, &now)? else {
            return Ok(false);
        };
        Ok(inventory.tests.iter().filter_map(|test| TestCase::parse(test, runner)).any(|case| {
            adapter.file_of(&case).is_ok_and(|file| file.ends_with('/')) && built_from_pick(&case)
        }))
    }
}
