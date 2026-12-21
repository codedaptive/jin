use cjin_cases::JinConfig;
use cjin_repo_git::Git;
use std::path::Path;
use std::time::Instant;

pub(crate) fn package_roots(top: &Path, mut config: JinConfig, end: Instant) -> Result<JinConfig, String> {
    if !config.runners.iter().any(|r| r.kind == "cargo") {
        return Ok(config);
    }
    let (present, _) = cjin_procedure::present_roots(&Git, top, &config.runners).map_err(crate::git_fault::git_fault)?;
    for (runner, kept) in config.runners.iter_mut().zip(present).filter(|(r, _)| r.kind == "cargo") {
        let roots: Vec<String> = kept.roots.iter().map(|r| r.path.clone()).collect();
        let mut paths = cjin_runner_cargo::package_roots(top, &roots, Some(end))?;
        paths.extend(runner.roots.iter().filter(|root| !kept.roots.contains(root)).map(|root| root.path.clone()));
        paths.sort();
        paths.dedup();
        runner.roots = paths.iter().map(|r| cjin_cases::TestRoot::from(r.as_str())).collect();
    }
    Ok(config)
}
