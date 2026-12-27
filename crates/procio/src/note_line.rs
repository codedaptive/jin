use crate::removals::REMOVALS;

pub fn note_line(line: String) {
    REMOVALS.lock().unwrap_or_else(|e| e.into_inner()).push(line);
}
