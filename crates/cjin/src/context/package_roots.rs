use cjin_cases::{JinConfig, TestRoot};
use cjin_repo::Repository;
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn package_roots(repo: &dyn Repository, top: &Path, mut config: JinConfig) -> Result<JinConfig, RunFault> {
    let (present, _) = cjin_procedure::present_roots(repo, top, &config.runners).map_err(cjin_procedure::git_fault)?;
    for (runner, kept) in config.runners.iter_mut().zip(present) {
        if runner.kind != "cargo" {
            continue;
        }
        let mut packages = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for root in kept.roots {
            match cjin_runner_cargo::package_roots(top, std::slice::from_ref(&root.path)) {
                Ok(paths) => packages.extend(paths),
                Err(RunFault::Failed(text)) if text.starts_with("1:") => continue,
                Err(fault) => return Err(fault),
            }
            seen.insert(root.path);
        }
        runner.roots.retain(|root| !packages.contains(&root.path) && seen.insert(root.path.clone()));
        runner.roots.splice(..0, packages.iter().map(|path| TestRoot::from(path.as_str())));
    }
    Ok(config)
}
