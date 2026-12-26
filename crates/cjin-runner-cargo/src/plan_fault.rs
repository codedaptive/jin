use cjin_cases::ToolFault;
use cjin_runner::{at_bound, ended_by_stop, ListingError};

pub(super) fn plan_fault(read_only: bool, error: String) -> ListingError {
    if !read_only || at_bound(&error) || ended_by_stop(&error) || ToolFault::from_text(&error).is_some() {
        return error.into();
    }
    let mut message = error.strip_prefix("1:").unwrap_or(&error).to_owned();
    if !message.contains("Next: cjin prove") {
        message.push_str("\nNext: cjin prove.");
    }
    ListingError::Pending { message, tracer_fault: false, tests: Vec::new(), fault: None }
}
