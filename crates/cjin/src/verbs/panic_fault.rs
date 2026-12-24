use std::any::Any;

pub(super) fn panic_fault(payload: &(dyn Any + Send)) -> String {
    let message = payload.downcast_ref::<&str>().copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic with no message");
    cjin_cases::ToolFault::internal().error(message)
}
