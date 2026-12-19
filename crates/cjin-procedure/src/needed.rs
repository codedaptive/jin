use crate::cases::{id_path, targets};
use crate::prove::Run;
use crate::scope::within;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase};

impl Run<'_> {
    pub(crate) fn needed(&self, id: &str, picked: &Selection)
        -> Result<(Vec<(String, String)>, Vec<(String, String)>), String> {
        let touched = self.scope.touched_undeclared();
        let mut roots = Vec::new();
        let mut faulted = Vec::new();
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                for target in targets(&self.scope, id, runner, &root.path, picked) {
                    match self.needs_target(id, runner, &target, picked, &touched) {
                        Ok(true) => roots.push((runner.name.clone(), target)),
                        Ok(false) => {}
                        Err(e) if cjin_runner::ended_by_stop(&e) || cjin_runner::at_bound(&e) => return Err(e),
                        Err(e) => faulted.push((format!("{}:{target}", runner.name), e)),
                    }
                }
            }
        }
        Ok((roots, faulted))
    }

    fn needs_target(&self, id: &str, runner: &RunnerConfig, target: &String, picked: &Selection,
        touched: &std::collections::BTreeSet<String>) -> Result<bool, String> {
        let inside = |path: &str| within(std::slice::from_ref(target), path);
        Ok(picked.files.keys().chain(picked.uncertain.keys()).any(|file| inside(file))
            || self.picked_input(runner, target, picked)?
            || picked.all.is_some()
            || picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).any(|case| inside(&id_path(&case)))
            || touched.iter().any(|file| inside(file) && self.scope.overlaps(id, file)))
    }
}
