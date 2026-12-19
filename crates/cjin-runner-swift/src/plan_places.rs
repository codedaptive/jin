use crate::{module_of, place_listed, Swift, Target};
use cjin_cases::{RunnerConfig, TestCase, TestKind};

impl Swift<'_> {
    pub(crate) fn plan_placed(&self, runner: &RunnerConfig, root: &str, ids: &[String]) -> Vec<String> {
        let Some(reads) = crate::kept_reads::kept_reads(self.ctx.state, root) else { return ids.to_vec() };
        self.ctx.evaluator.forget();
        if !cjin_runner::rows_current(self.ctx.evaluator, &reads) {
            return ids.to_vec();
        }
        let Ok(package) = self.package(runner, root) else { return ids.to_vec() };
        let targets = package.tests_in(root);
        let cases: Vec<_> = ids.iter().map(|id| TestCase::parse(id, runner)).collect();
        let mut ours = Vec::new();
        let mut unknown = Vec::new();
        for (id, case) in ids.iter().zip(&cases) {
            match case.as_ref().and_then(|case| listed_target(case, &targets)) {
                Some(pair) => ours.push(pair),
                None => unknown.push(id.clone()),
            }
        }
        let (_, _, failed) = place_listed::place_listed(self.available_ting(), &runner.name, root, &targets, &ours);
        if let Some(error) = failed {
            let _ = self.ting_failed.set(error);
        }
        unknown
    }
}

fn listed_target<'a>(case: &'a TestCase, targets: &'a [Target]) -> Option<(&'a str, &'a Target)> {
    let TestKind::Swift { node } = &case.kind else { return None };
    let (_, listed) = node.split_once("::")?;
    let module = module_of::module_of(listed);
    Some((listed, targets.iter().find(|t| t.module == module)?))
}
