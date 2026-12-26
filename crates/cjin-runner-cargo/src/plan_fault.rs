use cjin_cases::ToolFault;
use cjin_runner::{ListingError, RunFault};

pub(super) fn plan_fault(read_only: bool, fault: RunFault) -> ListingError {
    let error = match fault {
        RunFault::Failed(error) if read_only && ToolFault::from_text(&error).is_none() => error,
        fault => return fault.into(),
    };
    let mut message = error.strip_prefix("1:").unwrap_or(&error).to_owned();
    if !message.contains("Next: cjin prove") {
        message.push_str("\nNext: cjin prove.");
    }
    ListingError::Pending { message, tracer_fault: false, tests: Vec::new(), stop: None, fault: None }
}
