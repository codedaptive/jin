use cjin_runner::RunFault;

pub(super) fn base_commit(plan: bool, resolve: impl FnOnce() -> Result<String, RunFault>) -> Result<Option<String>, RunFault> {
    if plan {
        return Ok(None);
    }
    resolve().map(Some).map_err(cjin_procedure::git_fault)
}
