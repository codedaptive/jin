use cjin_runner::{FatalReach, ListingError, RunFault, StepFault};

pub(super) fn plan_fault(read_only: bool, fault: StepFault) -> ListingError {
    let error = match fault {
        StepFault::Run(RunFault::Failed(error)) if read_only => error,
        fault => return fault.into(),
    };
    let mut message = FatalReach::strip_build_failed(&error).to_owned();
    if !message.contains("Next: cjin prove") {
        message.push_str("\nNext: cjin prove.");
    }
    ListingError::Pending { message, tracer_reason: None, tests: Vec::new(), stop: None, faults: vec![], unkept: None }
}
