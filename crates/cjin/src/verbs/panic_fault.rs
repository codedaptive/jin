use std::any::Any;

pub(super) fn panic_fault(payload: &(dyn Any + Send)) -> String {
    if let Some(crate::context::SetupFailed(fault)) = payload.downcast_ref::<crate::context::SetupFailed>() {
        return fault.clone();
    }
    let message = payload.downcast_ref::<&str>().copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic with no message");
    cjin_cases::ToolFault::internal().error(message)
}
