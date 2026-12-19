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
        let built_from_pick = |case: &TestCase, file: &str| {
            unplaced_pick(file, picked.files.keys().chain(picked.uncertain.keys()).map(|f| adapter.builds_from(case, f)))
        };
        if let Some(listed) = self.listed.get(&source) {
            return Ok(listed.iter().any(|l| built_from_pick(&l.case, &l.file)));
        }
        let now = |row: &cjin_rows::Row| self.world.rows.current(row);
        let Some(inventory) = cjin_discovery::matching_inventory(self.world.store, &source, &now)? else {
            return Ok(false);
        };
        for case in inventory.tests.iter().filter_map(|test| TestCase::parse(test, runner)) {
            let file = adapter.file_of(&case).map_err(crate::file_of_fault::file_of_fault)?;
            if built_from_pick(&case, &file) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn unplaced_pick(file: &str, mut inputs: impl Iterator<Item = Option<bool>>) -> bool {
    file.ends_with('/') && inputs.any(|built| built == Some(true))
}

#[cfg(test)]
#[path = "picked_input_tests.rs"]
mod tests;
