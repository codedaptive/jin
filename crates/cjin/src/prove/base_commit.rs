use cjin_runner::{RunFault, StepFault};

pub(super) fn base_commit(plan: bool, resolve: impl FnOnce() -> Result<String, StepFault>) -> Result<Option<String>, RunFault> {
    if plan {
        return Ok(None);
    }
    resolve().map(Some).map_err(|fault| match fault {
        StepFault::Run(run) => run,
        StepFault::Tool(met) => RunFault::Failed(met.fault.error(&met.cause)),
    })
}
