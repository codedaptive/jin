use crate::cases::{id_path, targets};
use crate::prove::Run;
use crate::scope::within;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn needed(&self, id: &str, picked: &Selection) -> Result<Vec<(String, String, String)>, RunFault> {
        let touched = self.scope.touched_undeclared();
        let mut out = Vec::new();
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                for target in targets(&self.scope, id, runner, &root.path, picked).0 {
                    let inside = |path: &str| within(std::slice::from_ref(&target), path);
                    let named_file = picked.files.keys().chain(picked.uncertain.keys()).any(|file| inside(file))
                        || self.picked_input(runner, &target, picked)?;
                    let named_id = picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).any(|case| inside(&id_path(&case)));
                    let undeclared = touched.iter().any(|file| inside(file) && self.scope.overlaps(id, file));
                    if picked.all.is_some() || named_file || named_id || undeclared {
                        out.push((runner.name.clone(), root.path.clone(), target));
                    }
                }
            }
        }
        Ok(out)
    }
}
