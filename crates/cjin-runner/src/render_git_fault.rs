use crate::{RunFault, StepFault};

pub(crate) fn render_git_fault(step: StepFault) -> RunFault {
    match step {
        StepFault::Run(run) => run,
        StepFault::Tool(met) => RunFault::Failed(format!("4:{}; {}", met.cause, met.fault.line())),
    }
}
