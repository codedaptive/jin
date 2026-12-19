use crate::{place_listed, Swift, Target};
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};

impl Swift<'_> {
    pub(crate) fn plan_placed(&self, runner: &RunnerConfig, root: &str, ids: &[String]) -> Vec<String> {
        let Ok(package) = self.package(runner, root) else { return ids.to_vec() };
        let targets: Vec<Target> = package.targets.into_iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root))).collect();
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
    let module = listed.split(['.', '/']).next()?;
    Some((listed, targets.iter().find(|t| t.module == module)?))
}
