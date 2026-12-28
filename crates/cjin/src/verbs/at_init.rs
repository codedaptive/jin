use cjin_cases::ToolFault;

pub(super) fn at_init(fault: &ToolFault) -> ToolFault {
    if fault.reason != ToolFault::listing_incomplete().reason {
        return fault.clone();
    }
    ToolFault::listing_incomplete_at_init()
}
