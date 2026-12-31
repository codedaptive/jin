use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StepFault};

pub(super) fn base_commit(
    report: &mut Report, resolve: impl FnOnce() -> Result<String, StepFault>,
) -> Result<String, RunFault> {
    resolve().map_err(|fault| match fault {
        StepFault::Run(run) => run,
        StepFault::Tool(met) => {
            report.add_late_fault(LateFault { fault: met.fault.clone(), met: met.met });
            RunFault::Failed(met.fault.error(&met.cause))
        }
    })
}
