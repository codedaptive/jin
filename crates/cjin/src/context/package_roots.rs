use cjin_cases::{JinConfig, TestRoot};
use cjin_repo::Repository;
use cjin_runner::RunFault;
use std::path::Path;

pub(crate) fn package_roots(repo: &dyn Repository, top: &Path, mut config: JinConfig) -> Result<JinConfig, RunFault> {
    let (present, _) = cjin_procedure::present_roots(repo, top, &config.runners).map_err(cjin_procedure::git_fault)?;
    for (runner, kept) in config.runners.iter_mut().zip(present) {
        if runner.kind != "cargo" {
            continue;
        }
        let roots: Vec<_> = kept.roots.into_iter().map(|root| root.path).collect();
        let packages = cjin_runner_cargo::package_roots(top, &roots)?;
        runner.roots.retain(|root| !roots.contains(&root.path));
        runner.roots.splice(..0, packages.iter().map(|path| TestRoot::from(path.as_str())));
    }
    Ok(config)
}
