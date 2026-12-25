use crate::removals::REMOVALS;

pub fn take_removals() -> Vec<String> {
    let mut lines = std::mem::take(&mut *REMOVALS.lock().unwrap_or_else(|e| e.into_inner()));
    lines.sort();
    lines.dedup();
    lines
}
