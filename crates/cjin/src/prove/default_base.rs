use cjin_runner::RunFault;
use std::path::Path;

pub(super) fn default_base(top: &Path) -> Result<(String, cjin_procedure::DefaultBase), RunFault> {
    super::base_from::base_from(&|args: &[&str]| {
        cjin_repo_git::git_lines(top, args)?.into_iter().next()
            .filter(|line| !line.is_empty()).ok_or_else(|| format!("git {}: empty answer", args.join(" ")).into())
    })
}
