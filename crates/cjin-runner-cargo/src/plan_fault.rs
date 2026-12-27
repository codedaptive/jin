use cjin_runner::{ListingError, RunFault, StepFault};

pub(super) fn plan_fault(read_only: bool, fault: StepFault) -> ListingError {
    let error = match fault {
        StepFault::Run(RunFault::Failed(error)) if read_only => error,
        fault => return fault.into(),
    };
    let mut message = error.strip_prefix("1:").unwrap_or(&error).to_owned();
    if !message.contains("Next: cjin prove") {
        message.push_str("\nNext: cjin prove.");
    }
    ListingError::Pending { message, tracer_fault: false, tests: Vec::new(), stop: None, fault: None, changed: None }
}
