use crate::tracer_fault::FAULTS;

pub fn take_tracer_fault_line() -> Option<String> {
    let entries = std::mem::take(&mut *FAULTS.lock().unwrap_or_else(|e| e.into_inner()));
    if entries.is_empty() {
        return None;
    }
    Some(format!(
        "the tracer could not see {}; what was read there is unknown, and this alone holds no test. \
         If it recurs, report this tracer fault to Jin's creator.",
        entries.into_iter().collect::<Vec<_>>().join("; ")
    ))
}
