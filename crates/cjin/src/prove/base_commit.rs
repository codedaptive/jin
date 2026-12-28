use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StepFault};

pub(super) fn base_commit(
    plan: bool, given: bool, report: &mut Report, resolve: impl FnOnce() -> Result<String, StepFault>,
) -> Result<Option<String>, RunFault> {
    if plan && !given {
        return Ok(None);
    }
    resolve().map(|commit| (!plan).then_some(commit)).map_err(|fault| match fault {
        StepFault::Run(run) => run,
        StepFault::Tool(met) => {
            report.add_late_fault(LateFault { fault: met.fault.clone(), met: met.met });
            RunFault::Failed(met.fault.error(&met.cause))
        }
    })
}
